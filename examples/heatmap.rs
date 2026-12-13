use anvil_ui::heatmap;

use anvil_ui::Theme;
use anvil_ui::date_picker::Date;
use anvil_ui::date_range::add_days;
use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, hsla, prelude::*, px, size};
use gpui_platform::application;
use heatmap::Heatmap;

/// Deterministic LCG data: weekday-heavy, with a couple of streaks.
fn data(end: Date, days: i32, seed: u64) -> Vec<(Date, u32)> {
    let mut s = seed;
    (0..days)
        .map(|i| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let r = (s >> 33) as u32;
            let d = add_days(end, -i);
            let weekend = matches!(d.weekday(), 0 | 6);
            let streak = (40..56).contains(&i) || (120..130).contains(&i);
            let v = if streak { 8 + r % 12 } else if r % 100 < if weekend { 15 } else { 65 } { 1 + r % 9 } else { 0 };
            (d, v)
        })
        .collect()
}

struct Demo {
    end: Date,
    year: Vec<(Date, u32)>,
    small: Vec<(Date, u32)>,
    status: String,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_6()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(div().text_xl().child("Heatmap"))
            .child(
                Heatmap::new("year")
                    .end(self.end)
                    .values(self.year.clone())
                    .on_click(cx.listener(|this, (d, v): &(Date, u32), _, cx| {
                        this.status = format!("Clicked {d}: {v} contributions");
                        cx.notify();
                    })),
            )
            .child(
                Heatmap::new("small")
                    .end(self.end)
                    .weeks(20)
                    .levels(4)
                    .color(hsla(0.38, 0.7, 0.5, 1.))
                    .cell(px(14.))
                    .gap(px(4.))
                    .values(self.small.clone()),
            )
            .child(div().text_sm().text_color(theme.muted).child(self.status.clone()))
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(860.), px(420.)), cx);
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            |_, cx| {
                let end = Date::today();
                cx.new(|_| Demo { end, year: data(end, 371, 7), small: data(end, 140, 99), status: "Click a cell".into() })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
