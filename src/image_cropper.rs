//! Image cropper (react-easy-crop style): drag to pan, scroll to zoom, crop frame over a dimmed image.

use std::path::PathBuf;

use anvil_ui::Theme;
use gpui::{
    Context, EventEmitter, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ObjectFit, PathBuilder, Pixels, Render, ScrollEvent, StyledImage, Window, canvas, div,
    hsla, img, point, prelude::*, px,
};

/// Crop area as fractions (0..1) of the source image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CropRect {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Width.
    pub width: f32,
    /// Height.
    pub height: f32,
}

/// Emitted after a drag ends or the zoom changes.
pub enum ImageCropperEvent {
    /// The crop area changed.
    Change(CropRect),
}

const PAD: f32 = 16.;
const MIN_ZOOM: f32 = 1.;
const MAX_ZOOM: f32 = 3.;

/// Crop frame size (w, h) that fits the viewport (minus padding) at `aspect` (width / height).
pub fn frame_size(viewport: (f32, f32), aspect: f32) -> (f32, f32) {
    let w = (viewport.0 - 2. * PAD).min((viewport.1 - 2. * PAD) * aspect).max(1.);
    (w, w / aspect)
}

/// Pixels per source pixel at zoom 1: the smallest scale that covers the frame.
pub fn base_scale(frame: (f32, f32), natural: (f32, f32)) -> f32 {
    (frame.0 / natural.0).max(frame.1 / natural.1)
}

/// Clamps the image-centre offset (from the frame centre) so the displayed image `disp` covers `frame`.
pub fn clamp_offset(off: (f32, f32), disp: (f32, f32), frame: (f32, f32)) -> (f32, f32) {
    let lim = |d: f32, f: f32| ((d - f) / 2.).max(0.);
    let (lx, ly) = (lim(disp.0, frame.0), lim(disp.1, frame.1));
    (off.0.clamp(-lx, lx), off.1.clamp(-ly, ly))
}

/// Offset after zooming `old` -> `new` about the frame centre (the point under the centre stays put).
pub fn zoom_offset(off: (f32, f32), old: f32, new: f32) -> (f32, f32) {
    (off.0 * new / old, off.1 * new / old)
}

/// Crop area as fractions of the source image, for image scale `scale` (px per source px).
pub fn crop_rect(off: (f32, f32), scale: f32, natural: (f32, f32), frame: (f32, f32)) -> CropRect {
    let (dw, dh) = (natural.0 * scale, natural.1 * scale);
    CropRect {
        x: (dw / 2. - off.0 - frame.0 / 2.) / dw,
        y: (dh / 2. - off.1 - frame.1 / 2.) / dh,
        width: frame.0 / dw,
        height: frame.1 / dh,
    }
}

// ponytail: natural size comes from the caller; upgrade: read it from the loaded image asset.
// Also: no rotation, no pinch, no keyboard, wheel emits Change on every tick.
/// Image cropper entity; read the result with [`ImageCropper::crop`].
pub struct ImageCropper {
    path: PathBuf,
    natural: (f32, f32),
    aspect: f32,
    round: bool,
    viewport: (f32, f32),
    zoom: f32,
    /// Image centre relative to the frame centre, in px.
    offset: (f32, f32),
    /// (mouse position at press, offset at press)
    drag: Option<((f32, f32), (f32, f32))>,
}

impl EventEmitter<ImageCropperEvent> for ImageCropper {}

impl ImageCropper {
    /// Cropper for the image at `path` whose natural size in pixels is `natural_size`.
    pub fn new(path: impl Into<PathBuf>, natural_size: (u32, u32)) -> Self {
        Self {
            path: path.into(),
            natural: (natural_size.0.max(1) as f32, natural_size.1.max(1) as f32),
            aspect: 1.,
            round: false,
            viewport: (480., 320.),
            zoom: 1.,
            offset: (0., 0.),
            drag: None,
        }
    }

    /// Crop frame aspect ratio (width / height), e.g. `1.0` or `16. / 9.`.
    pub fn aspect(mut self, aspect: f32) -> Self {
        self.aspect = aspect.max(0.01);
        self
    }

    /// Circular frame (the crop area is still the bounding rect).
    pub fn round(mut self, round: bool) -> Self {
        self.round = round;
        self
    }

    /// Viewport size in px.
    pub fn viewport(mut self, width: Pixels, height: Pixels) -> Self {
        self.viewport = (f32::from(width), f32::from(height));
        self
    }

    /// Initial zoom, clamped to 1..=3.
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        self
    }

    /// Current zoom (1..=3).
    pub fn zoom_level(&self) -> f32 {
        self.zoom
    }

    /// Switches between round and square frame.
    pub fn set_round(&mut self, round: bool, cx: &mut Context<Self>) {
        self.round = round;
        cx.notify();
    }

    /// Sets the zoom (clamped to 1..=3) about the frame centre and emits `Change`.
    pub fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        let z = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        self.offset = zoom_offset(self.offset, self.zoom, z);
        self.zoom = z;
        self.offset = self.clamped(self.offset);
        cx.emit(ImageCropperEvent::Change(self.crop()));
        cx.notify();
    }

    /// Crop area as fractions of the source image.
    pub fn crop(&self) -> CropRect {
        crop_rect(self.offset, self.scale(), self.natural, self.frame())
    }

    fn frame(&self) -> (f32, f32) {
        frame_size(self.viewport, self.aspect)
    }

    fn scale(&self) -> f32 {
        base_scale(self.frame(), self.natural) * self.zoom
    }

    fn clamped(&self, off: (f32, f32)) -> (f32, f32) {
        let s = self.scale();
        clamp_offset(off, (self.natural.0 * s, self.natural.1 * s), self.frame())
    }
}

impl Render for ImageCropper {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let (vw, vh) = self.viewport;
        let (fw, fh) = self.frame();
        let s = self.scale();
        let (dw, dh) = (self.natural.0 * s, self.natural.1 * s);
        let (left, top) = (vw / 2. + self.offset.0 - dw / 2., vh / 2. + self.offset.1 - dh / 2.);
        let round = self.round;

        // Paints the dimmed mask (viewport minus frame) and follows the mouse window-wide while dragging.
        let overlay = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let c = bounds.center();
                let (hx, hy) = (px(fw / 2.), px(fh / 2.));
                let mut b = PathBuilder::fill();
                let (o, e) = (bounds.origin, bounds.bottom_right());
                b.add_polygon(&[o, point(e.x, o.y), e, point(o.x, e.y)], true);
                if round {
                    b.move_to(point(c.x - hx, c.y));
                    b.arc_to(point(hx, hy), px(0.), false, true, point(c.x + hx, c.y));
                    b.arc_to(point(hx, hy), px(0.), false, true, point(c.x - hx, c.y));
                    b.close();
                } else {
                    let (a, z) = (point(c.x - hx, c.y - hy), point(c.x + hx, c.y + hy));
                    b.add_polygon(&[a, point(z.x, a.y), z, point(a.x, z.y)], true);
                }
                if let Ok(path) = b.build() {
                    window.paint_path(path, hsla(0., 0., 0., 0.6));
                }
                let t = this.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, _, _, cx| {
                    t.update(cx, |s, cx| {
                        if let Some((m0, o0)) = s.drag {
                            let d = (f32::from(e.position.x) - m0.0, f32::from(e.position.y) - m0.1);
                            s.offset = s.clamped((o0.0 + d.0, o0.1 + d.1));
                            cx.notify();
                        }
                    })
                });
                window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                    this.update(cx, |s, cx| {
                        if s.drag.take().is_some() {
                            cx.emit(ImageCropperEvent::Change(s.crop()));
                        }
                    })
                });
            },
        )
        .absolute()
        .size_full();

        let frame = div()
            .absolute()
            .left(px((vw - fw) / 2.))
            .top(px((vh - fh) / 2.))
            .w(px(fw))
            .h(px(fh))
            .border_2()
            .border_color(theme.foreground);
        let frame = if round { frame.rounded_full() } else { frame };

        div()
            .id("anvil-image-cropper")
            .relative()
            .w(px(vw))
            .h(px(vh))
            .overflow_hidden()
            .rounded_xl()
            .bg(theme.surface)
            .cursor_grab()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, _, _| {
                    s.drag = Some(((f32::from(e.position.x), f32::from(e.position.y)), s.offset))
                }),
            )
            .on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| {
                let dy = f32::from(e.delta.pixel_delta(px(20.)).y);
                s.set_zoom(s.zoom * (1. + dy * 0.005), cx);
            }))
            .child(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .w(px(dw))
                    .h(px(dh))
                    .child(img(self.path.clone()).size_full().object_fit(ObjectFit::Fill)),
            )
            .child(overlay)
            .child(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    const NAT: (f32, f32) = (1650., 975.);

    #[test]
    fn frame_fits_viewport() {
        assert_eq!(frame_size((480., 320.), 1.), (288., 288.));
        let (w, h) = frame_size((480., 320.), 16. / 9.);
        assert!(close(w, 448.) && close(h, 252.));
    }

    #[test]
    fn clamp_keeps_frame_covered() {
        // image 400x200 under a 100x100 frame: x slack 150, y slack 50 each side
        assert_eq!(clamp_offset((999., -999.), (400., 200.), (100., 100.)), (150., -50.));
        assert_eq!(clamp_offset((10., 10.), (400., 200.), (100., 100.)), (10., 10.));
        // exactly covering: no slack
        assert_eq!(clamp_offset((5., 5.), (100., 100.), (100., 100.)), (0., 0.));
    }

    #[test]
    fn zoom_scales_offset_about_centre() {
        assert_eq!(zoom_offset((10., -20.), 1., 2.), (20., -40.));
        assert_eq!(zoom_offset((10., -20.), 2., 1.), (5., -10.));
    }

    #[test]
    fn crop_at_zoom_1_and_2() {
        let frame = (288., 288.);
        let s = base_scale(frame, NAT); // height fits exactly
        let r = crop_rect((0., 0.), s, NAT, frame);
        assert!(close(r.height, 1.) && close(r.y, 0.));
        assert!(close(r.width, 975. / 1650.) && close(r.x, (1. - 975. / 1650.) / 2.));
        // zoom 2: half the visible extent, still centred
        let r = crop_rect((0., 0.), s * 2., NAT, frame);
        assert!(close(r.height, 0.5) && close(r.y, 0.25));
        assert!(close(r.width, 975. / 1650. / 2.) && close(r.x, (1. - 975. / 1650. / 2.) / 2.));
        // panned to the left edge at zoom 1 (max positive offset) starts at x = 0
        let (dw, dh) = (NAT.0 * s, NAT.1 * s);
        let off = clamp_offset((1e6, 0.), (dw, dh), frame);
        assert!(close(crop_rect(off, s, NAT, frame).x, 0.));
    }
}
