//! File dropzone (react-dropzone style): drop or pick files, filter, list, per-file progress.

use std::path::{Path, PathBuf};

use gpui::{
    Context, EventEmitter, ExternalPaths, PathPromptOptions, SharedString, WeakEntity, Window, div,
    prelude::*, px,
};

use crate::Theme;
use crate::progress::Progress;

pub enum DropzoneEvent {
    Added(Vec<PathBuf>),
    Removed(PathBuf),
    Rejected(Vec<(PathBuf, String)>),
}

struct Entry {
    path: PathBuf,
    size: u64,
    progress: Option<f32>,
}

pub struct Dropzone {
    accept: Vec<String>,
    max_files: Option<usize>,
    files: Vec<Entry>,
    rejected: Vec<(PathBuf, String)>,
}

/// True when `accept` is empty or the path's extension (case-insensitive, no dot) is listed.
pub fn ext_ok(path: &Path, accept: &[String]) -> bool {
    accept.is_empty()
        || path.extension().and_then(|e| e.to_str()).is_some_and(|e| accept.iter().any(|a| a.eq_ignore_ascii_case(e)))
}

pub fn human_size(bytes: u64) -> String {
    let mut v = bytes as f64;
    let mut unit = 0;
    while v >= 1024. && unit < 4 {
        v /= 1024.;
        unit += 1;
    }
    if unit == 0 { format!("{bytes} B") } else { format!("{v:.1} {}", ["B", "KB", "MB", "GB", "TB"][unit]) }
}

fn name(p: &Path) -> String {
    p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned())
}

impl EventEmitter<DropzoneEvent> for Dropzone {}

impl Dropzone {
    pub fn new() -> Self {
        Self { accept: vec![], max_files: None, files: vec![], rejected: vec![] }
    }

    /// Accepted extensions without the dot, e.g. `["png", "jpg"]`. Empty = anything.
    pub fn accept(mut self, exts: &[&str]) -> Self {
        self.accept = exts.iter().map(|e| e.trim_start_matches('.').to_string()).collect();
        self
    }

    pub fn max_files(mut self, n: usize) -> Self {
        self.max_files = Some(n);
        self
    }

    pub fn files(&self) -> Vec<PathBuf> {
        self.files.iter().map(|f| f.path.clone()).collect()
    }

    /// Shows a progress bar on the file (0.0..=1.0); host drives it, e.g. during upload.
    pub fn set_progress(&mut self, path: &Path, value: f32, cx: &mut Context<Self>) {
        if let Some(f) = self.files.iter_mut().find(|f| f.path == path) {
            f.progress = Some(value);
            cx.notify();
        }
    }

    pub fn remove(&mut self, path: &Path, cx: &mut Context<Self>) {
        let before = self.files.len();
        self.files.retain(|f| f.path != path);
        if self.files.len() != before {
            cx.emit(DropzoneEvent::Removed(path.to_path_buf()));
            cx.notify();
        }
    }

    /// Validates and adds paths (also what drop and the picker call). Duplicates are ignored silently.
    pub fn add_paths(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let (mut added, mut rejected) = (vec![], vec![]);
        for p in paths {
            if self.files.iter().any(|f| &f.path == p) {
                continue;
            }
            // ponytail: metadata read on the UI thread; fine for local files, slow on network mounts.
            let meta = std::fs::metadata(p);
            let reason = match &meta {
                Err(_) => Some("Can't read file"),
                Ok(m) if m.is_dir() => Some("Folders aren't supported"),
                _ if !ext_ok(p, &self.accept) => Some("File type not accepted"),
                _ if self.max_files.is_some_and(|n| self.files.len() >= n) => Some("Too many files"),
                _ => None,
            };
            match (reason, meta) {
                (Some(r), _) => rejected.push((p.clone(), r.to_string())),
                (None, Ok(m)) => {
                    self.files.push(Entry { path: p.clone(), size: m.len(), progress: None });
                    added.push(p.clone());
                }
                _ => {}
            }
        }
        self.rejected = rejected.clone();
        if !added.is_empty() {
            cx.emit(DropzoneEvent::Added(added));
        }
        if !rejected.is_empty() {
            cx.emit(DropzoneEvent::Rejected(rejected));
        }
        cx.notify();
    }

    fn pick(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: self.max_files != Some(1),
            prompt: None,
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                this.update(cx, |t, cx| t.add_paths(&paths, cx)).ok();
            }
        })
        .detach();
    }
}

impl Default for Dropzone {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for Dropzone {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let hover = theme.primary;
        let hint = match (self.accept.is_empty(), self.max_files) {
            (true, None) => String::new(),
            (a, m) => format!(
                "{}{}",
                if a { String::new() } else { self.accept.join(", ").to_uppercase() },
                m.map_or(String::new(), |n| format!("{}up to {n} files", if a { "" } else { " · " })),
            ),
        };
        let area = div()
            .id("dropzone-area")
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .p_8()
            .rounded_xl()
            .border_2()
            .border_dashed()
            .border_color(theme.default)
            .cursor_pointer()
            .hover(move |s| s.border_color(hover))
            .drag_over::<ExternalPaths>(move |s, _, _, _| s.border_color(hover).bg(hover.opacity(0.1)))
            .on_drop(cx.listener(|this, d: &ExternalPaths, _, cx| this.add_paths(d.paths(), cx)))
            .on_click(cx.listener(|this, _, _, cx| this.pick(cx)))
            .child(div().font_weight(gpui::FontWeight::MEDIUM).child("Drop files here or click to browse"))
            .child(div().text_sm().text_color(theme.muted).child(hint));

        let rows = self.files.iter().map(|f| {
            let path = f.path.clone();
            let mut info = div().flex_1().min_w_0().flex().flex_col().gap_1().child(
                div()
                    .flex()
                    .justify_between()
                    .text_sm()
                    .child(div().truncate().child(name(&f.path)))
                    .child(div().text_color(theme.muted).child(human_size(f.size))),
            );
            if let Some(p) = f.progress {
                info = info.child(Progress::new().max(1.).value(p).size(crate::progress::Size::Sm));
            }
            div()
                .flex()
                .items_center()
                .gap_3()
                .px_3()
                .py_2()
                .rounded_lg()
                .border_1()
                .border_color(theme.border)
                .bg(theme.surface)
                .child(info)
                .child(
                    div()
                        .id(SharedString::from(format!("dz-rm-{}", f.path.display())))
                        .px_2()
                        .rounded_md()
                        .text_color(theme.muted)
                        .cursor_pointer()
                        .hover(|s| s.text_color(theme.danger))
                        .child("✕")
                        .on_click(cx.listener(move |this, _, _, cx| this.remove(&path, cx))),
                )
        });

        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .max_w(px(480.))
            .child(area)
            .children(self.rejected.iter().map(|(p, why)| {
                div().text_sm().text_color(theme.danger).child(format!("{}: {why}", name(p)))
            }))
            .children(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_and_size() {
        let acc = vec!["png".to_string()];
        assert!(ext_ok(Path::new("a.PNG"), &acc));
        assert!(!ext_ok(Path::new("a.txt"), &acc));
        assert!(!ext_ok(Path::new("noext"), &acc));
        assert!(ext_ok(Path::new("anything"), &[]));
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(5 * 1024 * 1024), "5.0 MB");
    }
}
