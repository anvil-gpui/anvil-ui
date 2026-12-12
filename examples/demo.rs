use anvil_ui::{
    Badge, Button, Card, Checkbox, Input, InputEvent, Modal, Switch, Theme, badge,
    button::{Color, Size, Variant},
    input, tooltip,
};
use gpui::{
    App, Bounds, Context, Entity, FontWeight, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use gpui_platform::application;

struct Demo {
    clicks: usize,
    agree: bool,
    notify: bool,
    open: bool,
    name: Entity<Input>,
    email: Entity<Input>,
    inputs: Vec<Entity<Input>>,
}

impl Demo {
    fn new(cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| Input::new(cx).label("Name").placeholder("Ada Lovelace"));
        let email = cx.new(|cx| {
            Input::new(cx)
                .label("Email")
                .placeholder("you@example.com")
                .variant(input::Variant::Bordered)
                .description("We never share it.")
        });
        cx.subscribe(&name, |_, _, _: &InputEvent, cx| cx.notify()).detach();
        cx.subscribe(&email, |_, email, _: &InputEvent, cx| {
            email.update(cx, |email, cx| {
                let bad = !email.text().is_empty() && !email.text().contains('@');
                email.set_error(bad.then(|| "Write an email address with an @.".into()), cx);
            });
        })
        .detach();

        let inputs = [
            ("Faded", input::Variant::Faded, input::Size::Sm, false),
            ("Underlined", input::Variant::Underlined, input::Size::Md, false),
            ("Disabled", input::Variant::Flat, input::Size::Lg, true),
        ]
        .into_iter()
        .map(|(label, variant, size, disabled)| {
            cx.new(|cx| {
                Input::new(cx)
                    .label(label)
                    .placeholder("Type here")
                    .variant(variant)
                    .size(size)
                    .disabled(disabled)
            })
        })
        .collect();

        Self { clicks: 0, agree: true, notify: false, open: false, name, email, inputs }
    }
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let row = |variant: Variant| {
            div().flex().gap_3().items_center().children(
                [Color::Default, Color::Primary, Color::Danger]
                    .into_iter()
                    .enumerate()
                    .map(move |(i, color)| {
                        let name = ["Default", "Primary", "Danger"][i];
                        Button::new(SharedString::from(format!("{name}-{}", variant as u8)), name)
                            .variant(variant)
                            .color(color)
                    }),
            )
        };
        let name = self.name.read(cx).text().to_string();

        let buttons = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().text_xl().child("Button"))
            .child(row(Variant::Solid))
            .child(row(Variant::Bordered))
            .child(row(Variant::Flat))
            .child(row(Variant::Ghost))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_center()
                    .child(Button::new("sm", "Small").size(Size::Sm).color(Color::Primary))
                    .child(Button::new("md", "Medium").color(Color::Primary))
                    .child(Button::new("lg", "Large").size(Size::Lg).color(Color::Primary))
                    .child(Button::new("off", "Disabled").disabled(true)),
            )
            .child(
                div()
                    .flex()
                    .gap_3()
                    .items_center()
                    .child(Button::new("count", "Click me").color(Color::Primary).tooltip(tooltip::tooltip("Adds one")).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.clicks += 1;
                            cx.notify();
                        }),
                    ))
                    .child(format!("Clicked {} times", self.clicks)),
            );

        let inputs = div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap_4()
            .child(div().text_xl().child("Input"))
            .child(self.name.clone())
            .child(div().text_sm().text_color(theme.muted).child(if name.is_empty() {
                "Type your name above.".to_string()
            } else {
                format!("Hello, {name}.")
            }))
            .child(self.email.clone())
            .children(self.inputs.iter().cloned());

        let more = div()
            .w(px(300.))
            .flex()
            .flex_col()
            .gap_4()
            .child(div().text_xl().child("More"))
            .child(Checkbox::new("agree").label("I agree to the terms").checked(self.agree).on_change(
                cx.listener(|this, v: &bool, _, cx| {
                    this.agree = *v;
                    cx.notify();
                }),
            ))
            .child(Switch::new("notify").label("Notifications").checked(self.notify).on_change(
                cx.listener(|this, v: &bool, _, cx| {
                    this.notify = *v;
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Badge::new("New").color(badge::Color::Primary))
                    .child(Badge::new("Beta").variant(badge::Variant::Flat).color(badge::Color::Primary))
                    .child(Badge::new("Failing").variant(badge::Variant::Bordered).color(badge::Color::Danger))
                    .child(Badge::new("Online").variant(badge::Variant::Dot).color(badge::Color::Primary)),
            )
            .child(
                Card::new()
                    .header(div().font_weight(FontWeight::MEDIUM).child("Delete project"))
                    .child(div().text_sm().text_color(theme.muted).child("This removes the project and its builds."))
                    .footer(Button::new("del", "Delete…").color(Color::Danger).size(Size::Sm).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.open = true;
                            cx.notify();
                        }),
                    )),
            )
            .when(self.open, |d| {
                let close = cx.listener(|this, _: &(), _, cx| {
                    this.open = false;
                    cx.notify();
                });
                let close = std::rc::Rc::new(close);
                let (c1, c2, c3) = (close.clone(), close.clone(), close);
                d.child(
                    Modal::new("confirm")
                        .title("Delete project?")
                        .on_close(move |w, cx| c1(&(), w, cx))
                        .child("You can't undo this.")
                        .footer(
                            div()
                                .flex()
                                .gap_2()
                                .child(Button::new("cancel", "Cancel").variant(Variant::Flat).on_click(move |_, w, cx| c2(&(), w, cx)))
                                .child(Button::new("ok", "Delete").color(Color::Danger).on_click(move |_, w, cx| c3(&(), w, cx))),
                        ),
                )
            });

        div()
            .size_full()
            .flex()
            .gap_12()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(buttons)
            .child(inputs)
            .child(more)
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(1320.), px(680.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(Demo::new),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
