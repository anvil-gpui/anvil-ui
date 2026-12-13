use anvil_ui::otp_input;

use anvil_ui::Theme;
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use otp_input::{OtpEvent, OtpInput};

struct Demo {
    code: Entity<OtpInput>,
    verify: Entity<OtpInput>,
    alnum: Entity<OtpInput>,
    off: Entity<OtpInput>,
    status: String,
    verified: String,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let line = |s: &str| div().text_sm().text_color(theme.muted).child(s.to_string());
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("OTP input"))
            .child(self.code.clone())
            .child(line(&self.status))
            .child(
                div()
                    .id("clear")
                    .text_sm()
                    .text_color(theme.primary)
                    .cursor_pointer()
                    .child("Clear")
                    .on_click(cx.listener(|this, _, _, cx| this.code.update(cx, |o, cx| o.clear(cx)))),
            )
            .child(self.verify.clone())
            .child(line(&self.verified))
            .child(self.alnum.clone())
            .child(self.off.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(480.), px(640.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| {
                    let code = cx.new(|cx| OtpInput::new(cx).length(6).groups(&[3, 3]).label("Code"));
                    cx.subscribe(&code, |this: &mut Demo, _, ev: &OtpEvent, cx| {
                        match ev {
                            OtpEvent::Change(v) => this.status = format!("Value: {v} ({})", this.code.read(cx).value().len()),
                            OtpEvent::Complete(v) => this.status = format!("Complete: {v}"),
                        }
                        cx.notify();
                    })
                    .detach();
                    let verify = cx.new(|cx| {
                        OtpInput::new(cx).length(6).groups(&[3, 3]).label("Verify (try 424242)").invalid(false)
                    });
                    cx.subscribe(&verify, |this: &mut Demo, o, ev: &OtpEvent, cx| {
                        match ev {
                            OtpEvent::Change(_) => o.update(cx, |o, cx| o.set_invalid(false, cx)),
                            OtpEvent::Complete(v) if v == "424242" => this.verified = "Verified!".into(),
                            OtpEvent::Complete(_) => {
                                this.verified = "Wrong code".into();
                                o.update(cx, |o, cx| o.set_invalid(true, cx));
                            }
                        }
                        cx.notify();
                    })
                    .detach();
                    let alnum = cx.new(|cx| {
                        OtpInput::new(cx).length(4).numeric(false).masked(true).label("Alphanumeric, masked")
                    });
                    let off = cx.new(|cx| OtpInput::new(cx).length(4).label("Disabled").disabled(true));
                    Demo {
                        code,
                        verify,
                        alnum,
                        off,
                        status: "Value: ".into(),
                        verified: String::new(),
                    }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
