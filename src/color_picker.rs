//! Colour picker in the style of react-colorful: saturation/value square, hue strip, hex field.

use gpui::{
    Bounds, Context, Entity, EventEmitter, Hsla, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Rgba, Window, canvas, div, hsla, linear_color_stop, linear_gradient,
    prelude::*, px, relative, white,
};

use anvil_ui::{Input, InputEvent, Theme};

/// Emitted whenever the colour changes.
pub enum ColorPickerEvent {
    Change(Hsla),
}

/// HSV (all 0..1) to gpui's HSL.
pub fn hsv_to_hsla(h: f32, s: f32, v: f32) -> Hsla {
    let l = v * (1. - s / 2.);
    let sl = if l <= 0. || l >= 1. { 0. } else { (v - l) / l.min(1. - l) };
    hsla(h, sl, l, 1.)
}

/// Inverse of `hsv_to_hsla` (alpha ignored).
pub fn hsla_to_hsv(c: Hsla) -> (f32, f32, f32) {
    let v = c.l + c.s * c.l.min(1. - c.l);
    let s = if v <= 0. { 0. } else { 2. * (1. - c.l / v) };
    (c.h, s, v)
}

/// "#rrggbb".
pub fn to_hex(c: Hsla) -> String {
    let r = Rgba::from(c);
    let b = |x: f32| (x.clamp(0., 1.) * 255.).round() as u8;
    format!("#{:02x}{:02x}{:02x}", b(r.r), b(r.g), b(r.b))
}

/// Accepts "#rgb", "rgb", "#rrggbb", "rrggbb".
pub fn parse_hex(s: &str) -> Option<Hsla> {
    let s = s.trim().trim_start_matches('#');
    if !s.is_ascii() || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let full: String = match s.len() {
        3 => s.chars().flat_map(|c| [c, c]).collect(),
        6 => s.to_string(),
        _ => return None,
    };
    let n = u32::from_str_radix(&full, 16).ok()?;
    Some(Rgba { r: (n >> 16 & 255) as f32 / 255., g: (n >> 8 & 255) as f32 / 255., b: (n & 255) as f32 / 255., a: 1. }.into())
}

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    Sv,
    Hue,
}

// ponytail: no keyboard (arrow nudging) and no alpha channel; the sv square is a two-gradient stack.
pub struct ColorPicker {
    h: f32,
    s: f32,
    v: f32,
    swatches: Vec<Hsla>,
    input: Entity<Input>,
    stale_text: bool,
    sv_bounds: Bounds<Pixels>,
    hue_bounds: Bounds<Pixels>,
    dragging: Option<Drag>,
}

impl EventEmitter<ColorPickerEvent> for ColorPicker {}

impl ColorPicker {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| Input::new(cx));
        cx.subscribe(&input, |this, input, _: &InputEvent, cx| {
            if let Some(c) = parse_hex(input.read(cx).text()) {
                // typed text stays as typed; also skips the echo of our own set_text
                if to_hex(c) != to_hex(this.get_value()) {
                    this.set_hsv_from(c);
                    this.stale_text = false;
                    cx.emit(ColorPickerEvent::Change(this.get_value()));
                    cx.notify();
                }
            }
        })
        .detach();
        Self {
            h: 0.6, s: 0.8, v: 0.9,
            swatches: Vec::new(),
            input,
            stale_text: true,
            sv_bounds: Bounds::default(),
            hue_bounds: Bounds::default(),
            dragging: None,
        }
    }

    /// Initial colour (builder). The getter is `get()` since `value` is taken.
    pub fn value(mut self, c: Hsla) -> Self {
        self.set_hsv_from(c);
        self
    }

    pub fn swatches(mut self, swatches: impl IntoIterator<Item = Hsla>) -> Self {
        self.swatches = swatches.into_iter().collect();
        self
    }

    pub fn get_value(&self) -> Hsla {
        hsv_to_hsla(self.h, self.s, self.v)
    }

    pub fn set_value(&mut self, c: Hsla, cx: &mut Context<Self>) {
        self.set_hsv_from(c);
        self.changed(cx);
    }

    fn set_hsv_from(&mut self, c: Hsla) {
        let (h, s, v) = hsla_to_hsv(c);
        // greys and black carry no hue: keep the old one so the strip doesn't jump
        if s > 0. && v > 0. {
            self.h = h;
        }
        self.s = s;
        self.v = v;
        self.stale_text = true;
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.stale_text = true;
        cx.emit(ColorPickerEvent::Change(self.get_value()));
        cx.notify();
    }

    fn drag_to(&mut self, kind: Drag, p: Point<Pixels>, cx: &mut Context<Self>) {
        let b = if kind == Drag::Sv { self.sv_bounds } else { self.hue_bounds };
        let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
        if w <= 0. || h <= 0. {
            return;
        }
        let fx = (f32::from(p.x - b.left()) / w).clamp(0., 1.);
        match kind {
            Drag::Hue => self.h = fx,
            Drag::Sv => {
                self.s = fx;
                self.v = 1. - (f32::from(p.y - b.top()) / h).clamp(0., 1.);
            }
        }
        self.changed(cx);
    }

    /// Records the area's bounds and follows the mouse window-wide while dragging it.
    fn probe(&self, kind: Drag, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        canvas(
            {
                let this = this.clone();
                move |bounds, _, cx| {
                    this.update(cx, |s, _| match kind {
                        Drag::Sv => s.sv_bounds = bounds,
                        Drag::Hue => s.hue_bounds = bounds,
                    })
                }
            },
            move |_, _, window, _| {
                let t = this.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, _, _, cx| {
                    t.update(cx, |s, cx| {
                        if s.dragging == Some(kind) {
                            s.drag_to(kind, e.position, cx);
                        }
                    })
                });
                window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                    this.update(cx, |s, _| s.dragging = None)
                });
            },
        )
        .absolute()
        .size_full()
    }
}

fn thumb() -> gpui::Div {
    div().absolute().size(px(16.)).ml(px(-8.)).mt(px(-8.)).rounded_full().border_2().border_color(white()).shadow_md()
}

impl Render for ColorPicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        if self.stale_text {
            self.stale_text = false;
            let hex = to_hex(self.get_value());
            self.input.update(cx, |i, cx| i.set_text(hex, cx));
        }
        let cur = self.get_value();
        let pure = hsv_to_hsla(self.h, 1., 1.);

        // saturation (x) over value (y): white -> hue, then transparent -> black on top
        let square = div()
            .relative()
            .w_full()
            .h(px(160.))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, cx.listener(|s, e: &MouseDownEvent, _, cx| {
                s.dragging = Some(Drag::Sv);
                s.drag_to(Drag::Sv, e.position, cx);
            }))
            .child(
                div().absolute().size_full().rounded_lg().overflow_hidden()
                    .child(div().absolute().size_full().bg(linear_gradient(90., linear_color_stop(white(), 0.), linear_color_stop(pure, 1.))))
                    .child(div().absolute().size_full().bg(linear_gradient(180., linear_color_stop(hsla(0., 0., 0., 0.), 0.), linear_color_stop(hsla(0., 0., 0., 1.), 1.)))),
            )
            .child(thumb().left(relative(self.s)).top(relative(1. - self.v)).bg(cur))
            .child(self.probe(Drag::Sv, cx));

        // ponytail: gradients take two stops, so the rainbow is six abutting segments
        let strip = div()
            .relative()
            .w_full()
            .h(px(12.))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, cx.listener(|s, e: &MouseDownEvent, _, cx| {
                s.dragging = Some(Drag::Hue);
                s.drag_to(Drag::Hue, e.position, cx);
            }))
            .child(
                div().absolute().size_full().flex().rounded_full().overflow_hidden().children((0..6).map(|i| {
                    let a = hsla(i as f32 / 6., 1., 0.5, 1.);
                    let b = hsla((i + 1) as f32 / 6., 1., 0.5, 1.);
                    div().flex_1().h_full().bg(linear_gradient(90., linear_color_stop(a, 0.), linear_color_stop(b, 1.)))
                })),
            )
            .child(thumb().left(relative(self.h)).top(px(6.)).bg(pure))
            .child(self.probe(Drag::Hue, cx));

        let row = div()
            .flex()
            .items_center()
            .gap_3()
            .child(div().size_8().flex_none().rounded_full().bg(cur).border_1().border_color(theme.border))
            .child(div().flex_1().child(self.input.clone()));

        let swatches = (!self.swatches.is_empty()).then(|| {
            div().flex().flex_wrap().gap_2().children(self.swatches.iter().enumerate().map(|(i, &c)| {
                div()
                    .id(("anvil-swatch", i))
                    .size_6()
                    .rounded_full()
                    .bg(c)
                    .border_1()
                    .border_color(theme.border)
                    .cursor_pointer()
                    .on_click(cx.listener(move |s, _, _, cx| s.set_value(c, cx)))
            }))
        });

        div()
            .w(px(240.))
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded_xl()
            .bg(theme.surface)
            .border_1()
            .border_color(theme.border)
            .child(square)
            .child(strip)
            .child(row)
            .children(swatches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        assert_eq!(to_hex(parse_hex("#ff8000").unwrap()), "#ff8000");
        assert_eq!(to_hex(parse_hex("0af").unwrap()), "#00aaff");
        assert_eq!(to_hex(parse_hex("FFF").unwrap()), "#ffffff");
        assert!(parse_hex("#ff").is_none() && parse_hex("zzzzzz").is_none() && parse_hex("").is_none());
    }

    #[test]
    fn hsv_roundtrip() {
        for (h, s, v) in [(0.1, 0.5, 0.7), (0.6, 1., 1.), (0.9, 0.2, 0.3)] {
            let (h2, s2, v2) = hsla_to_hsv(hsv_to_hsla(h, s, v));
            assert!((h - h2).abs() < 1e-4 && (s - s2).abs() < 1e-4 && (v - v2).abs() < 1e-4);
        }
        assert_eq!(to_hex(hsv_to_hsla(0., 1., 1.)), "#ff0000");
        assert_eq!(to_hex(hsv_to_hsla(0.5, 0., 1.)), "#ffffff");
        assert_eq!(to_hex(hsv_to_hsla(0.5, 0.7, 0.)), "#000000");
    }
}
