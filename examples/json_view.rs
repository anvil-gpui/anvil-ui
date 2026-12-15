//! JsonView demo: API response tree with expand / collapse all and a selected-path readout.
use anvil_ui::json_view::{JsonView, JsonViewEvent};
use anvil_ui::{Button, Theme};
use gpui::{
    App, Bounds, Context, Entity, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use gpui_platform::application;

const RESPONSE: &str = r#"{
  "status": "ok",
  "data": {
    "users": [
      {
        "id": 1, "name": "Ada Lovelace", "email": "ada@example.com", "active": true, "score": 98.5,
        "address": { "street": "12 Analytical Way", "city": "London", "geo": { "lat": 51.5074, "lng": -0.1278 } },
        "tags": ["admin", "math", "early-adopter"]
      },
      {
        "id": 2, "name": "Grace Hopper", "email": "grace@example.com", "active": true, "score": 1.2e2,
        "address": { "street": "1 Compiler Rd", "city": "Arlington", "geo": { "lat": 38.88, "lng": -77.09 } },
        "tags": ["navy", "cobol"]
      },
      {
        "id": 3, "name": "Linus Östberg", "email": null, "active": false, "score": 0,
        "address": null,
        "tags": []
      }
    ],
    "meta": { "page": 1, "per_page": 3, "total": 42, "next": "/api/users?page=2", "prev": null }
  },
  "errors": []
}"#;

struct Demo {
    view: Entity<JsonView>,
    selected: Option<SharedString>,
}

impl Render for Demo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("JsonView"))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Button::new("expand", "Expand all").on_click(cx.listener(|this, _, _, cx| {
                        this.view.update(cx, |v, cx| v.expand_all(cx))
                    })))
                    .child(Button::new("collapse", "Collapse all").on_click(cx.listener(|this, _, _, cx| {
                        this.view.update(cx, |v, cx| v.collapse_all(cx))
                    }))),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.surface)
                    .py_2()
                    .child(self.view.clone()),
            )
            .child(div().text_sm().text_color(theme.muted).child(match &self.selected {
                Some(p) => format!("Selected: {p}"),
                None => "Click a row to select it".to_string(),
            }))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(720.), px(760.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                cx.new(|cx| {
                    let view = cx.new(|_| JsonView::new(RESPONSE).expect("valid sample JSON"));
                    cx.subscribe(&view, |this: &mut Demo, _, ev: &JsonViewEvent, cx| {
                        let JsonViewEvent::Select(p) = ev;
                        this.selected = Some(p.clone());
                        cx.notify();
                    })
                    .detach();
                    Demo { view, selected: None }
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
