//! Segmented control (Mantine style): options in a rounded track with a raised thumb that slides to the selection.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, Bounds, ClickEvent, Context, EventEmitter, FocusHandle, Focusable,
    FontWeight, IntoElement, KeyBinding, Pixels, Render, SharedString, Window, actions, canvas, div,
    ease_out_quint, prelude::*, px, transparent_black,
};

use crate::Theme;

actions!(anvil_segmented, [Previous, Next]);

const CONTEXT: &str = "AnvilSegmented";

/// Register key bindings (left/right); call once at startup.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("left", Previous, Some(CONTEXT)),
        KeyBinding::new("right", Next, Some(CONTEXT)),
    ]);
}

/// Control height and text size.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

/// Thumb color.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Color {
    /// Neutral raised thumb.
    #[default]
    Default,
    /// Primary-filled thumb with primary foreground text.
    Primary,
}

/// Emitted when the user changes the selection.
pub enum SegmentedEvent {
    /// The newly selected index.
    Change(usize),
}

/// Nearest enabled index from `from` in direction `dir` (+1 / -1), skipping disabled ones; `None` at the ends.
pub fn next_enabled(disabled: &[bool], from: usize, dir: isize) -> Option<usize> {
    let mut i = from as isize + dir;
    while (0..disabled.len() as isize).contains(&i) {
        if !disabled[i as usize] {
            return Some(i as usize);
        }
        i += dir;
    }
    None
}

/// Segmented control entity. Build inside `cx.new(|cx| Segmented::new(cx).item("A").item("B"))`.
// ponytail: a click mid-slide restarts from the target rect, not the thumb's current position; no wrap-around on arrows.
pub struct Segmented {
    items: Vec<(SharedString, bool)>,
    selected: usize,
    size: Size,
    color: Color,
    full_width: bool,
    disabled: bool,
    /// Thumb rect (x, y, w, h) the slide animation starts from; `None` until the first selection change.
    from: Option<[f32; 4]>,
    anim_key: usize,
    track: Bounds<Pixels>,
    bounds: Vec<Bounds<Pixels>>,
    focus: FocusHandle,
}

impl EventEmitter<SegmentedEvent> for Segmented {}

impl Focusable for Segmented {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Segmented {
    /// An empty, medium, default-colored control with the first option selected.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            items: vec![],
            selected: 0,
            size: Size::Md,
            color: Color::Default,
            full_width: false,
            disabled: false,
            from: None,
            anim_key: 0,
            track: Bounds::default(),
            bounds: vec![],
            focus: cx.focus_handle(),
        }
    }

    /// Append an option.
    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push((label.into(), false));
        self.bounds.push(Bounds::default());
        self
    }

    /// Append a disabled option.
    pub fn item_disabled(mut self, label: impl Into<SharedString>) -> Self {
        self = self.item(label);
        if let Some(last) = self.items.last_mut() {
            last.1 = true;
        }
        self
    }

    /// Initially selected index.
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    /// Control size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Thumb color.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Equal-width segments filling the parent.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Disable the whole control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Currently selected index.
    pub fn index(&self) -> usize {
        self.selected
    }

    /// Select `i` (ignored if out of range, disabled or already selected), sliding the thumb and emitting `Change`.
    pub fn select(&mut self, i: usize, cx: &mut Context<Self>) {
        if i == self.selected || self.items.get(i).is_none_or(|it| it.1) {
            return;
        }
        self.from = self.rect(self.selected);
        self.anim_key += 1;
        self.selected = i;
        cx.emit(SegmentedEvent::Change(i));
        cx.notify();
    }

    fn step(&mut self, dir: isize, cx: &mut Context<Self>) {
        let disabled: Vec<bool> = self.items.iter().map(|it| it.1).collect();
        if let (false, Some(i)) = (self.disabled, next_enabled(&disabled, self.selected, dir)) {
            self.select(i, cx);
        }
    }

    /// Segment `i` as (x, y, w, h) relative to the track, once measured.
    fn rect(&self, i: usize) -> Option<[f32; 4]> {
        let b = self.bounds.get(i).filter(|b| b.size.width > px(0.))?;
        Some([
            f32::from(b.origin.x - self.track.origin.x),
            f32::from(b.origin.y - self.track.origin.y),
            f32::from(b.size.width),
            f32::from(b.size.height),
        ])
    }
}

impl Render for Segmented {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let this = cx.entity();
        let (fill, on_fill) = match self.color {
            Color::Default => (theme.default, theme.foreground),
            Color::Primary => (theme.primary, theme.primary_foreground),
        };
        let focused = self.focus.is_focused(window);

        // Measures the track so the thumb can be positioned relative to it.
        let track_probe = canvas(
            {
                let this = this.clone();
                move |b, _, cx| {
                    this.update(cx, |s, cx| {
                        if s.track != b {
                            s.track = b;
                            cx.notify();
                        }
                    })
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();

        // Thumb: absolute, slides from the previous segment rect to the selected one (also between unequal widths).
        let thumb = self.rect(self.selected).map(|to| {
            let from = self.from.unwrap_or(to);
            let base = div().absolute().top(px(to[1])).h(px(to[3])).rounded_lg().bg(fill);
            let base = if self.color == Color::Default { base.shadow_sm() } else { base };
            base.with_animation(
                ("anvil-segmented-thumb", self.anim_key),
                Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()),
                move |el, t| {
                    el.left(px(from[0] + (to[0] - from[0]) * t))
                        .top(px(from[1] + (to[1] - from[1]) * t))
                        .w(px(from[2] + (to[2] - from[2]) * t))
                },
            )
        });

        let segments = self.items.iter().enumerate().map(|(i, (label, off))| {
            let active = i == self.selected;
            let mut seg = div()
                .id(("anvil-segmented-item", i))
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .px_3()
                .font_weight(FontWeight::MEDIUM)
                .text_color(if active {
                    on_fill
                } else {
                    theme.muted
                })
                .child(label.clone())
                .child(
                    canvas(
                        {
                            let this = this.clone();
                            move |b, _, cx| {
                                this.update(cx, |s, cx| {
                                    if s.bounds.get(i) != Some(&b) {
                                        s.bounds[i] = b;
                                        cx.notify();
                                    }
                                })
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                );
            seg = match self.size {
                Size::Sm => seg.h(px(28.)).text_xs(),
                Size::Md => seg.h(px(32.)).text_sm(),
                Size::Lg => seg.h(px(40.)).text_base(),
            };
            if self.full_width {
                // basis 0 so all segments are equal width regardless of label length
                seg = seg.flex_1().w_0();
            }
            if *off {
                seg = seg.opacity(0.4).cursor_not_allowed();
            } else if !self.disabled {
                let fg = theme.foreground;
                seg = seg.cursor_pointer().on_click(cx.listener(move |s, _: &ClickEvent, window, cx| {
                    window.focus(&s.focus, cx);
                    s.select(i, cx);
                }));
                if !active {
                    seg = seg.hover(move |st| st.text_color(fg));
                }
            }
            seg
        });

        let mut track = div()
            .id("anvil-segmented")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .relative()
            .flex()
            .items_center()
            .p_1()
            .rounded_xl()
            .bg(theme.default.opacity(0.4))
            .border_1()
            .border_color(if focused { theme.primary } else { transparent_black() });
        track = if self.full_width { track.w_full() } else { track.flex_none().self_start() };
        if self.disabled {
            track = track.opacity(0.5).cursor_not_allowed();
        }
        track
            .on_action(cx.listener(|s, _: &Previous, _, cx| s.step(-1, cx)))
            .on_action(cx.listener(|s, _: &Next, _, cx| s.step(1, cx)))
            .child(track_probe)
            .children(thumb)
            .children(segments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_enabled_skips_disabled() {
        let d = [false, true, false, true];
        assert_eq!(next_enabled(&d, 0, 1), Some(2));
        assert_eq!(next_enabled(&d, 2, -1), Some(0));
        assert_eq!(next_enabled(&d, 2, 1), None); // only a disabled option remains
        assert_eq!(next_enabled(&d, 0, -1), None);
        assert_eq!(next_enabled(&[], 0, 1), None);
    }
}
