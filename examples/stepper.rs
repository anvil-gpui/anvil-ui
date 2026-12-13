//! Stepper demo: signup wizard with validation + vertical order timeline.
use anvil_ui::stepper::{Stepper, StepperEvent};
use anvil_ui::{Button, Input, Theme};
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    wizard: Entity<Stepper>,
    email: Entity<Input>,
    name: Entity<Input>,
    order: Entity<Stepper>,
}

impl Demo {
    /// Validates the current step; marks it as error on failure.
    fn next(&mut self, cx: &mut Context<Self>) {
        let step = self.wizard.read(cx).active();
        let ok = match step {
            0 => {
                let ok = self.email.read(cx).text().contains('@');
                self.email.update(cx, |i, cx| i.set_error((!ok).then(|| "Enter a valid email".into()), cx));
                ok
            }
            1 => {
                let ok = !self.name.read(cx).text().trim().is_empty();
                self.name.update(cx, |i, cx| i.set_error((!ok).then(|| "Name is required".into()), cx));
                ok
            }
            _ => true,
        };
        self.wizard.update(cx, |s, cx| {
            s.set_error(step, !ok, cx);
            if ok {
                s.next(cx);
            }
        });
    }
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let w = self.wizard.read(cx);
        let (active, done) = (w.active(), w.is_completed());
        let body = match active {
            _ if done => div().child("Account created. Welcome aboard!"),
            0 => div().child(self.email.clone()),
            1 => div().child(self.name.clone()),
            _ => div().child(format!(
                "Confirm: {} <{}>",
                self.name.read(cx).text(),
                self.email.read(cx).text()
            )),
        };
        let buttons = div()
            .flex()
            .gap_2()
            .child(
                Button::new("back", "Back")
                    .disabled(active == 0 || done)
                    .on_click(cx.listener(|this, _, _, cx| this.wizard.update(cx, |s, cx| s.back(cx)))),
            )
            .child(
                Button::new("next", if active == 2 { "Finish" } else { "Next" })
                    .color(anvil_ui::button::Color::Primary)
                    .disabled(done)
                    .on_click(cx.listener(|this, _, _, cx| this.next(cx))),
            );
        let order = self.order.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_5()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Stepper"))
            .child(self.wizard.clone())
            .child(div().min_h(px(90.)).child(body))
            .child(buttons)
            .child(div().text_lg().child("Order tracking"))
            .child(order)
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(640.), px(720.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let wizard = cx.new(|_| {
                        Stepper::new()
                            .step_with("Account", "Your email")
                            .step_with("Profile", "About you")
                            .step_with("Confirm", "Review")
                            .allow_jump(true)
                    });
                    cx.subscribe(&wizard, |_, _, _: &StepperEvent, cx| cx.notify()).detach();
                    let order = cx.new(|_| {
                        Stepper::new()
                            .vertical(true)
                            .step_with("Order placed", "Mon 9:12")
                            .step_with("Packed", "Mon 14:30")
                            .step_with("Shipped", "Tue 08:05")
                            .step_with("Out for delivery", "Expected Wed")
                            .step_with("Delivered", "Expected Wed")
                            .active_step(2)
                    });
                    Demo {
                        wizard,
                        email: cx.new(|cx| Input::new(cx).label("Email").placeholder("you@example.com")),
                        name: cx.new(|cx| Input::new(cx).label("Name").placeholder("Ada Lovelace")),
                        order,
                    }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
