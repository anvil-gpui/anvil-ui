//! Image cropper demo: pan/zoom docs/demo-shell.png with a round or square frame.
use anvil_ui::image_cropper::{ImageCropper, ImageCropperEvent};
use anvil_ui::{Button, Theme};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    cropper: Entity<ImageCropper>,
    round: bool,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let c = self.cropper.read(cx);
        let (zoom, r) = (c.zoom_level(), c.crop());
        let round = self.round;
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Image cropper"))
            .child(self.cropper.clone())
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Button::new("square", "Square").disabled(!round).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.round = false;
                            this.cropper.update(cx, |c, cx| c.set_round(false, cx));
                        },
                    )))
                    .child(Button::new("round", "Round").disabled(round).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.round = true;
                            this.cropper.update(cx, |c, cx| c.set_round(true, cx));
                        },
                    ))),
            )
            .child(div().text_sm().text_color(theme.muted).child(format!("Zoom {zoom:.2}x (scroll to zoom, drag to pan)")))
            .child(div().text_sm().text_color(theme.muted).child(format!(
                "Crop x {:.3}  y {:.3}  w {:.3}  h {:.3}",
                r.x, r.y, r.width, r.height
            )))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(560.), px(640.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let cropper = cx.new(|_| {
                        ImageCropper::new(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/demo-shell.png"), (1650, 975))
                    });
                    cx.subscribe(&cropper, |_, _, _: &ImageCropperEvent, cx| cx.notify()).detach();
                    Demo { cropper, round: false }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
