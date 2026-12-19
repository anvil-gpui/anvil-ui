use anvil_ui::{
    Chat, ChatEvent, DonutChart, HotkeyRecorder, NodeGraph, Tour, TourStep, chat::Role, node_graph::{Edge, Node},
    Gantt, GanttTask, MonthEvent, MonthView, TagsInput, VirtualList, month_view::WeekStart,
    ImageCropper, JsonView, Segmented, Terminal, Time, TimePicker,
    HoverCard, NavLink, NavigationMenu, NumberInput, Rating, Timeline, TimelineItem,
    Dropzone, Menubar, Sidebar, SidebarGroup, SidebarItem, SortItem, Sortable, Stepper,
    DiffView, Heatmap, Markdown, OtpEvent, OtpInput, ScheduleItem, Scheduler, SchedulerEvent,
    date_picker::Date, date_range::add_days,
    Carousel, CodeBlock, ContextMenu, ContextMenuEvent, DateRangePicker, MenuItem, MultiSelect,
    code_block::Lang,
    AreaChart, BarChart, Column, DataGrid, Kanban, KanbanCard, KanbanEvent, Notice, Sonner, Tree, TreeEvent,
    TreeNode,
    Autocomplete, ColorPicker, ColorPickerEvent, Command, CommandEvent, CommandItem, Panel, PanelGroup,
    Alert, Breadcrumbs, Chip, DatePicker, Drawer, Kbd, Link, Listbox, Pagination, Popover, Skeleton,
    Table, Textarea, alert, chip, listbox, table,
    Accordion, Avatar, AvatarGroup, Divider, Dropdown, Progress, RadioGroup, Select, Slider,
    Spinner, Tabs, Toast, Toaster, avatar, toast,
    Badge, Button, Card, Checkbox, Input, InputEvent, Modal, Switch, Theme, badge,
    button::{Color, Size, Variant},
    input, tooltip,
};
use gpui::{
    App, Bounds, Context, Entity, FontWeight, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};
use gpui_platform::application;

gpui::actions!(demo, [TogglePalette]);
#[cfg(target_os = "macos")]
const TOGGLE_KEY: &str = "cmd-k";
#[cfg(not(target_os = "macos"))]
const TOGGLE_KEY: &str = "ctrl-k";

struct Demo {
    clicks: usize,
    agree: bool,
    notify: bool,
    open: bool,
    name: Entity<Input>,
    email: Entity<Input>,
    inputs: Vec<Entity<Input>>,
    page: usize,
    plan: Option<usize>,
    faq: Vec<usize>,
    upload: f32,
    last_action: SharedString,
    slider: Entity<Slider>,
    select: Entity<Select>,
    dropdown: Entity<Dropdown>,
    toaster: Entity<Toaster>,
    tags: Vec<SharedString>,
    loaded: bool,
    drawer: bool,
    table_page: usize,
    row: Option<usize>,
    pick: Option<usize>,
    bio: Entity<Textarea>,
    date: Entity<DatePicker>,
    popover: Entity<Popover>,
    cmd: Entity<Command>,
    last_cmd: SharedString,
    animal: Entity<Autocomplete>,
    color: Entity<ColorPicker>,
    panels: Entity<PanelGroup>,
    focus: gpui::FocusHandle,
    grid: Entity<DataGrid>,
    board: Entity<Kanban>,
    tree: Entity<Tree>,
    sonner: Entity<Sonner>,
    menu: Entity<ContextMenu>,
    stack: Entity<MultiSelect>,
    dates: Entity<DateRangePicker>,
    slides: Entity<Carousel>,
    diff: Entity<DiffView>,
    sched: Entity<Scheduler>,
    otp: Entity<OtpInput>,
    activity: Vec<(Date, u32)>,
    sidebar: Entity<Sidebar>,
    menubar: Entity<Menubar>,
    stepper: Entity<Stepper>,
    timeline: Entity<Stepper>,
    sortable: Entity<Sortable>,
    dropzone: Entity<Dropzone>,
    nav: Entity<NavigationMenu>,
    qty: Entity<NumberInput>,
    stars: Entity<Rating>,
    card: Entity<HoverCard>,
    seg: Entity<Segmented>,
    time: Entity<TimePicker>,
    crop: Entity<ImageCropper>,
    json: Entity<JsonView>,
    term: Entity<Terminal>,
    gantt: Entity<Gantt>,
    month: Entity<MonthView>,
    topics: Entity<TagsInput>,
    vlist: Entity<VirtualList>,
    graph: Entity<NodeGraph>,
    chat: Entity<Chat>,
    donut: Entity<DonutChart>,
    hotkey: Entity<HotkeyRecorder>,
    tour: Entity<Tour>,
}

impl Demo {
    fn docs_page(&self) -> impl IntoElement {
        const DOC: &str = "# Release notes\n\nAnvil UI **0.1** ships *fifty-six* components. Read the [README](https://github.com/anvil-gpui/anvil-ui) or run `cargo run --example demo`.\n\n> Every component is plain Rust: builders, enums and listeners.\n\n## Checklist\n\n- [x] Markdown and diff viewer\n- [x] Week scheduler\n- [ ] Rich text editor\n\n| Component | Kind |\n|---|---|\n| Markdown | Stateless |\n| DiffView | Entity |\n\n```rust\nlet md = Markdown::new(\"notes\", source);\n```\n";
        div()
            .size_full()
            .flex()
            .gap_8()
            .child(
                div()
                    .id("docs-md")
                    .w(px(460.))
                    .h_full()
                    .overflow_y_scroll()
                    .child(Markdown::new("demo-md", DOC)),
            )
            .child(div().id("docs-diff").flex_1().h_full().overflow_y_scroll().child(self.diff.clone()))
    }

    fn studio_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tour = self.tour.read(cx);
        let start = self.tour.clone();
        div()
            .size_full()
            .flex()
            .gap_8()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(tour.target("graph", self.graph.clone()).flex_1().min_h_0())
                    .child(
                        div()
                            .flex()
                            .gap_8()
                            .child(tour.target("donut", self.donut.clone()))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_4()
                                    .child(tour.target("hotkey", self.hotkey.clone()))
                                    .child(div().flex().child(
                                        Button::new("take-tour", "Take the tour")
                                            .color(Color::Primary)
                                            .on_click(move |_, w, cx| start.update(cx, |t, cx| t.start(w, cx))),
                                    ).child(self.tour.clone())),
                            ),
                    ),
            )
            .child(tour.target("chat", self.chat.clone()).w(px(400.)).h_full())
    }

    fn planning_page(&self) -> impl IntoElement {
        let heading = |t: &'static str| div().text_xl().child(t);
        div()
            .size_full()
            .flex()
            .gap_8()
            .child(
                div()
                    .w(px(380.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(heading("Tags input"))
                    .child(self.topics.clone())
                    .child(heading("Virtual list (100,000 rows)"))
                    .child(div().flex_1().min_h(px(200.)).child(self.vlist.clone())),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(div().h(px(226.)).child(self.gantt.clone()))
                    .child(div().flex_1().min_h_0().child(self.month.clone())),
            )
    }

    fn tools_page(&self) -> impl IntoElement {
        let heading = |t: &'static str| div().text_xl().child(t);
        div()
            .size_full()
            .flex()
            .gap_8()
            .child(
                div()
                    .w(px(440.))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(heading("Segmented control"))
                    .child(self.seg.clone())
                    .child(heading("Time picker"))
                    .child(self.time.clone())
                    .child(heading("Image cropper"))
                    .child(self.crop.clone()),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(heading("JSON viewer"))
                    .child(div().h(px(260.)).child(self.json.clone()))
                    .child(heading("Terminal"))
                    .child(div().flex_1().min_h(px(160.)).child(self.term.clone())),
            )
    }

    fn site_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let heading = |t: &'static str| div().text_xl().child(t);
        let releases = Timeline::new()
            .active(2)
            .item(TimelineItem::new("Repo created").time("Dec 13").bullet("✓"))
            .item(TimelineItem::new("Basic set").description("32 components").time("Dec 13").bullet("✓"))
            .item(TimelineItem::new("Flagship batches").description("Command palette to Sortable list").time("Dec 14"))
            .item(TimelineItem::new("0.1 on crates.io").description("Known-limits list first").time("Soon"));
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_8()
            .child(div().p_2().rounded_xl().bg(theme.surface).child(self.nav.clone()))
            .child(
                div()
                    .flex()
                    .gap_12()
                    .child(div().w(px(320.)).flex().flex_col().gap_4().child(heading("Timeline")).child(releases))
                    .child(
                        div()
                            .w(px(300.))
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(heading("Number input"))
                            .child(self.qty.clone())
                            .child(heading("Rating"))
                            .child(self.stars.clone())
                            .child(heading("Hover card"))
                            .child(div().flex().gap_1().child("Built by").child(self.card.clone())),
                    ),
            )
    }

    fn shell_page(&self) -> impl IntoElement {
        let heading = |t: &'static str| div().text_xl().child(t);
        div()
            .size_full()
            .flex()
            .gap_8()
            .child(div().h_full().rounded_xl().overflow_hidden().child(self.sidebar.clone()))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(self.menubar.clone())
                    .child(self.stepper.clone())
                    .child(
                        div()
                            .flex()
                            .gap_8()
                            .child(div().flex_1().flex().flex_col().gap_4().child(heading("Sortable list")).child(self.sortable.clone()))
                            .child(div().flex_1().flex().flex_col().gap_4().child(heading("File dropzone")).child(self.dropzone.clone())),
                    ),
            )
            .child(div().w(px(220.)).flex().flex_col().gap_4().child(heading("Order")).child(self.timeline.clone()))
    }

    fn planner_page(&self) -> impl IntoElement {
        let today = Date::new(2026, 12, 13);
        div()
            .size_full()
            .flex()
            .gap_8()
            .child(div().flex_1().h_full().child(self.sched.clone()))
            .child(
                div()
                    .w(px(420.))
                    .flex()
                    .flex_col()
                    .gap_8()
                    .child(div().text_xl().child("Activity"))
                    .child(Heatmap::new("demo-heat").end(today).weeks(26).values(self.activity.clone()))
                    .child(div().text_xl().child("Sign in"))
                    .child(self.otp.clone()),
            )
    }

    fn content_page(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        const CODE: &str = r#"use anvil_ui::{Command, CommandItem, Theme};

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.set_global(Theme::dark());
        // ctrl-k opens the palette
        let palette = cx.new(|cx| Command::new(cx)
            .group("Files", vec![CommandItem::new("lib", "src/lib.rs")]));
    });
}"#;
        let heading = |t: &'static str| div().text_xl().child(t);
        let left = div()
            .w(px(380.))
            .flex()
            .flex_col()
            .gap_4()
            .child(heading("Context menu"))
            .child(self.menu.clone())
            .child(heading("Multi-select"))
            .child(self.stack.clone())
            .child(heading("Date range"))
            .child(self.dates.clone());
        let right = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap_4()
            .child(heading("Carousel"))
            .child(self.slides.clone())
            .child(heading("Code block"))
            .child(
                CodeBlock::new("demo-code", CODE)
                    .language(Lang::Rust)
                    .filename("src/main.rs")
                    .line_numbers(true)
                    .highlight_lines(5..=6),
            );
        div().flex().gap_12().child(left).child(right)
    }

    fn boards_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let heading = |t: &'static str| div().text_xl().child(t);
        let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        let stars = [12., 30., 55., 70., 96., 140., 180., 230., 260., 320., 390., 470.];
        let forks = [1., 3., 6., 8., 12., 15., 21., 26., 30., 38., 44., 52.];
        let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let builds = [14., 22., 19., 27., 31., 8., 5.];
        let selected = self.grid.read(cx).selected_rows().len();
        let top = div()
            .flex()
            .gap_6()
            .h(px(300.))
            .child(
                div()
                    .w(px(240.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(heading("Tree"))
                    .child(
                        div()
                            .flex_1()
                            .rounded_xl()
                            .border_1()
                            .border_color(theme.border)
                            .overflow_hidden()
                            .child(self.tree.clone()),
                    ),
            )
            .child(
                div()
                    .w(px(400.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(heading("Charts"))
                    .child(
                        AreaChart::new("stars")
                            .height(px(150.))
                            .data(months.iter().zip(stars).map(|(m, v)| ((*m).into(), v)).collect())
                            .series("Forks", forks.to_vec(), gpui::hsla(0.42, 0.6, 0.5, 1.)),
                    )
                    .child(
                        BarChart::new("builds")
                            .height(px(110.))
                            .data(days.iter().zip(builds).map(|(d, v)| ((*d).into(), v)).collect()),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap_3()
                            .child(heading("Data grid"))
                            .child(div().text_sm().text_color(theme.muted).child(format!("100,000 rows · {selected} selected"))),
                    )
                    .child(div().flex_1().child(self.grid.clone())),
            );
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(top)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap_3()
                            .child(heading("Kanban"))
                            .child(div().text_sm().text_color(theme.muted).child("Drag a card to another column")),
                    )
                    .child(self.board.clone()),
            )
    }

    fn flagship_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let color = self.color.read(cx).get_value();
        let animal = self.animal.read(cx).value().unwrap_or("none".into());
        let left = div()
            .w(px(300.))
            .flex()
            .flex_col()
            .gap_4()
            .child(div().text_xl().child("Command palette"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(Button::new("palette", "Open palette").color(Color::Primary).on_click(cx.listener(
                        |this, _, w, cx| this.cmd.update(cx, |c, cx| c.open(w, cx)),
                    )))
                    .child(Kbd::secondary("k")),
            )
            .child(div().text_sm().text_color(theme.muted).child(format!("Last command: {}", self.last_cmd)))
            .child(div().text_xl().child("Autocomplete"))
            .child(self.animal.clone())
            .child(div().text_sm().text_color(theme.muted).child(format!("Picked: {animal}")));
        let middle = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().text_xl().child("Color picker"))
            .child(self.color.clone())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(div().size(px(32.)).rounded_lg().bg(color))
                    .child(div().text_sm().text_color(theme.muted).child(anvil_ui::color_picker::to_hex(color))),
            );
        let right = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().text_xl().child("Resizable panels"))
            .child(
                div()
                    .h(px(420.))
                    .rounded_xl()
                    .overflow_hidden()
                    .border_1()
                    .border_color(theme.border)
                    .child(self.panels.clone()),
            );
        div().flex().gap_12().child(left).child(middle).child(right)
    }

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

        let slider = cx.new(|cx| Slider::new(cx).label("Volume").show_value(true).value(40.));
        let select = cx.new(|cx| {
            Select::new(cx).label("Framework").placeholder("Pick one").options(["GPUI", "Iced", "egui", "Slint"])
        });
        let me = cx.entity().downgrade();
        let action = move |name: &'static str| {
            let me = me.clone();
            move |_: &mut Window, cx: &mut App| {
                me.update(cx, |this, cx| {
                    this.last_action = name.into();
                    cx.notify();
                })
                .ok();
            }
        };
        let dropdown = cx.new(|cx| {
            Dropdown::new(cx, "Actions")
                .item("New file", action("New file"))
                .item("Copy link", action("Copy link"))
                .separator()
                .danger_item("Delete file", action("Delete file"))
        });
        let toaster = cx.new(|_| Toaster::new());
        let bio = cx.new(|cx| {
            Textarea::new(cx).label("Bio").placeholder("A few lines about you").description("Enter adds a new line.")
        });
        let date = cx.new(|cx| DatePicker::new(cx).label("Release date").placeholder("Pick a date"));
        let popover = cx.new(|cx| {
            Popover::new(cx)
                .trigger(|_, _| Button::new("pop", "What is GPUI?").variant(Variant::Bordered).into_any_element())
                .content(|_, cx| {
                    let muted = Theme::of(cx).muted;
                    div()
                        .w(px(240.))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("GPUI"))
                        .child(div().text_xs().text_color(muted).child("The GPU UI framework behind the Zed editor."))
                        .into_any_element()
                })
        });
        cx.subscribe(&bio, |_, _, _, cx| cx.notify()).detach();
        let item = |id: &'static str, label: &'static str| CommandItem::new(id, label);
        let cmd = cx.new(|cx| {
            Command::new(cx)
                .placeholder("Type a command or search...")
                .group(
                    "Suggestions",
                    vec![
                        item("new-file", "New file").shortcut("ctrl n"),
                        item("open-folder", "Open folder").shortcut("ctrl o"),
                        item("toggle-theme", "Toggle theme").keywords(["dark", "light"]),
                    ],
                )
                .group(
                    "Files",
                    vec![item("lib", "src/lib.rs"), item("button", "src/button.rs"), item("readme", "README.md")],
                )
                .group(
                    "Settings",
                    vec![item("keys", "Keyboard shortcuts").shortcut("ctrl k ctrl s"), item("font", "Font size")],
                )
        });
        cx.subscribe(&cmd, |this, _, e: &CommandEvent, cx| {
            let CommandEvent::Select(id) = e;
            this.last_cmd = id.clone();
            cx.notify();
        })
        .detach();
        let animal = cx.new(|cx| {
            Autocomplete::new(cx).label("Favourite animal").placeholder("Search animals").items([
                "Badger", "Cat", "Dog", "Fox", "Hedgehog", "Koala", "Narwhal", "Otter", "Panda", "Quokka", "Sloth",
                "Tiger",
            ])
        });
        let swatch = |h: f32| gpui::hsla(h / 360., 0.75, 0.55, 1.);
        let color = cx.new(|cx| {
            ColorPicker::new(cx).value(swatch(212.)).swatches([swatch(0.), swatch(32.), swatch(140.), swatch(212.), swatch(280.)])
        });
        cx.subscribe(&color, |_, _, _: &ColorPickerEvent, cx| cx.notify()).detach();
        let sonner = cx.new(|_| Sonner::new());
        let names = ["Ada", "Alan", "Grace", "Edsger", "Barbara", "Donald", "Linus", "Margaret"];
        let statuses = ["Active", "Invited", "Paused"];
        let rows = (0..100_000usize)
            .map(|i| {
                vec![
                    SharedString::from((i + 1).to_string()),
                    SharedString::from(format!("{} {}", names[i % names.len()], i / names.len())),
                    SharedString::from(format!("{:.2}", ((i * 7919) % 100_000) as f32 / 100.)),
                    SharedString::from(statuses[(i / 3) % 3]),
                ]
            })
            .collect();
        let grid = cx.new(|cx| {
            DataGrid::new(cx)
                .column(Column::new("id", "ID").width(px(80.)).sortable(true).align_right(true))
                .column(Column::new("name", "Name").width(px(170.)).sortable(true))
                .column(Column::new("amount", "Amount").width(px(110.)).sortable(true).align_right(true))
                .column(Column::new("status", "Status").sortable(true))
                .rows(rows)
                .striped(true)
        });
        let board = cx.new(|cx| {
            Kanban::new(cx)
                .column(
                    "todo",
                    "To do",
                    vec![
                        KanbanCard::new("rich-text", "Rich text editor").tag("flagship"),
                        KanbanCard::new("domain", "Custom domain for the site"),
                    ],
                )
                .column(
                    "doing",
                    "In progress",
                    vec![KanbanCard::new("grid", "Data grid column reorder").tag("feature")],
                )
                .column("done", "Done", vec![KanbanCard::new("palette", "Command palette").tag("flagship")])
        });
        cx.subscribe(&board, |this, b, e: &KanbanEvent, cx| {
            let KanbanEvent::Move { card, to_column, .. } = e;
            let col = b.read(cx).columns()[*to_column].title.clone();
            let n = Notice::new(format!("Moved to {col}")).description(format!("Card {card}"));
            this.sonner.update(cx, |s, cx| s.push(n, cx));
        })
        .detach();
        let files = ["lib.rs", "button.rs", "chart.rs", "data_grid.rs", "kanban.rs", "sonner.rs", "tree.rs"];
        let tree = cx.new(|cx| {
            Tree::new(cx)
                .nodes(vec![
                    TreeNode::branch(
                        "src",
                        "src",
                        files.iter().map(|f| TreeNode::leaf(format!("src/{f}"), *f)).collect(),
                    ),
                    TreeNode::branch(
                        "examples",
                        "examples",
                        vec![TreeNode::leaf("examples/demo.rs", "demo.rs")],
                    ),
                    TreeNode::branch(
                        "big",
                        "big (5,000 files)",
                        (0..5_000).map(|i| TreeNode::leaf(format!("big/{i}"), format!("file_{i}.txt"))).collect(),
                    ),
                    TreeNode::leaf("Cargo.toml", "Cargo.toml"),
                    TreeNode::leaf("README.md", "README.md"),
                ])
                .expanded(["src"])
        });
        cx.subscribe(&tree, |this, _, e: &TreeEvent, cx| {
            let TreeEvent::Select(id) = e;
            let n = Notice::new("Opened").description(id.clone());
            this.sonner.update(cx, |s, cx| s.push(n, cx));
        })
        .detach();
        let menu = cx.new(|cx| {
            ContextMenu::new(cx)
                .items(vec![
                    MenuItem::action("copy", "Copy").shortcut("Ctrl+C"),
                    MenuItem::action("paste", "Paste").shortcut("Ctrl+V"),
                    MenuItem::action("undo", "Undo").shortcut("Ctrl+Z").disabled(),
                    MenuItem::separator(),
                    MenuItem::label("View"),
                    MenuItem::checkbox("minimap", "Show minimap", true),
                    MenuItem::submenu(
                        "Share",
                        vec![MenuItem::action("link", "Copy link"), MenuItem::action("gist", "Create gist")],
                    ),
                    MenuItem::separator(),
                    MenuItem::action("delete", "Delete").danger(),
                ])
                .area(|_, cx| {
                    let theme = Theme::of(cx);
                    div()
                        .h(px(96.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_xl()
                        .border_2()
                        .border_dashed()
                        .border_color(theme.border)
                        .text_sm()
                        .text_color(theme.muted)
                        .child("Right-click here")
                        .into_any_element()
                })
        });
        cx.subscribe(&menu, |this, _, e: &ContextMenuEvent, cx| {
            let text = match e {
                ContextMenuEvent::Action(id) => format!("Menu: {id}"),
                ContextMenuEvent::Toggle(id, on) => format!("Menu: {id} {}", if *on { "on" } else { "off" }),
            };
            this.sonner.update(cx, |s, cx| s.push(Notice::new(text), cx));
        })
        .detach();
        let stack = cx.new(|cx| {
            MultiSelect::new(cx)
                .label("Tech stack")
                .placeholder("Search or add")
                .options(["Rust", "GPUI", "Go", "Python", "TypeScript", "Zig", "Swift", "Postgres", "Redis", "Linux"])
                .selected(["Rust", "GPUI"])
                .creatable(true)
        });
        let dates = cx.new(|cx| DateRangePicker::new(cx).label("Release window").placeholder("Pick a date range"));
        let slides = cx.new(|cx| {
            let mut c = Carousel::new(cx).height(px(170.)).loop_(true).autoplay(Some(std::time::Duration::from_secs(4)));
            for (title, sub, a, b) in [
                ("46 components", "From Button to Carousel", 0x006fee, 0x00b7fa),
                ("Native on the GPU", "No webview, no runtime", 0xf31260, 0xf5a524),
                ("One theme", "Light and dark from one struct", 0x17c964, 0x006fee),
            ] {
                c = c.slide(move |_, _| {
                    div()
                        .size_full()
                        .rounded_xl()
                        .bg(gpui::linear_gradient(
                            135.,
                            gpui::linear_color_stop(gpui::rgb(a), 0.),
                            gpui::linear_color_stop(gpui::rgb(b), 1.),
                        ))
                        .flex()
                        .flex_col()
                        .justify_end()
                        .px_20()
                        .py_6()
                        .text_color(gpui::rgb(0xffffff))
                        .child(div().text_2xl().font_weight(FontWeight::BOLD).child(title))
                        .child(div().text_sm().opacity(0.85).child(sub))
                        .into_any_element()
                });
            }
            c
        });
        const OLD: &str = "pub fn total(items: &[Item]) -> u32 {\n    let mut sum = 0;\n    for item in items {\n        sum += item.price;\n    }\n    sum\n}\n\npub fn label(n: u32) -> String {\n    format!(\"{n} items\")\n}\n\npub fn is_empty(items: &[Item]) -> bool {\n    items.len() == 0\n}\n";
        const NEW: &str = "pub fn total(items: &[Item]) -> u32 {\n    items.iter().map(|i| i.price).sum()\n}\n\npub fn label(n: u32) -> String {\n    format!(\"{n} items\")\n}\n\npub fn is_empty(items: &[Item]) -> bool {\n    items.is_empty()\n}\n";
        let diff = cx.new(|cx| {
            DiffView::new(cx).old(OLD).new_text(NEW).language(anvil_ui::code_block::Lang::Rust).filename("src/cart.rs")
        });
        let monday = Date::new(2026, 12, 7);
        let d = |n| add_days(monday, n);
        let item = |id: &str, title: &str, day: Date, start: u16, end: u16, color: anvil_ui::chip::Color| ScheduleItem {
            id: id.to_string().into(),
            title: title.to_string().into(),
            day,
            start,
            end,
            color,
        };
        use anvil_ui::chip::Color as C;
        let mut items: Vec<ScheduleItem> =
            (0..5).map(|i| item(&format!("standup{i}"), "Standup", d(i), 9 * 60 + 30, 10 * 60, C::Default)).collect();
        items.extend([
            item("design", "Design review", d(1), 13 * 60, 15 * 60, C::Primary),
            item("sync", "Roadmap sync", d(2), 11 * 60, 12 * 60 + 30, C::Primary),
            item("oncall", "Incident handoff", d(2), 12 * 60, 13 * 60, C::Danger),
            item("one", "1:1 with Sam", d(4), 14 * 60, 14 * 60 + 30, C::Primary),
        ]);
        let sched = cx.new(|cx| Scheduler::new(cx).week_of(monday).events(items).hours(8..20).now(d(1), 10 * 60 + 15));
        cx.subscribe(&sched, |this, s, e: &SchedulerEvent, cx| {
            let text = match e {
                SchedulerEvent::Moved(id, ..) => format!("Moved {id}"),
                SchedulerEvent::Resized(id, _) => format!("Resized {id}"),
                SchedulerEvent::Selected(_) => return,
                SchedulerEvent::Created(day, a, b) => {
                    let (day, a, b) = (*day, *a, *b);
                    s.update(cx, |s, cx| {
                        s.push_event(
                            ScheduleItem { id: format!("new{a}{b}").into(), title: "New event".into(), day, start: a, end: b, color: C::Primary },
                            cx,
                        )
                    });
                    format!("Created {}:{:02} to {}:{:02}", a / 60, a % 60, b / 60, b % 60)
                }
            };
            this.sonner.update(cx, |s, cx| s.push(Notice::new(text), cx));
        })
        .detach();
        let otp = cx.new(|cx| OtpInput::new(cx).length(6).groups(&[3, 3]).label("Verification code"));
        cx.subscribe(&otp, |this, _, e: &OtpEvent, cx| {
            if let OtpEvent::Complete(code) = e {
                this.sonner.update(cx, |s, cx| s.push(Notice::new(format!("Code {code} entered")), cx));
            }
        })
        .detach();
        let today = Date::new(2026, 12, 13);
        let mut seed = 7u64;
        let sidebar = cx.new(|_| {
            Sidebar::new()
                .selected("p-beta")
                .expanded(["projects"])
                .header(|c| div().text_sm().font_weight(FontWeight::SEMIBOLD).child(if c { "A" } else { "Anvil Inc." }).into_any_element())
                .footer(|c| div().text_sm().child(if c { "JD" } else { "Jane Doe" }).into_any_element())
                .groups(vec![
                    SidebarGroup::new("Platform", vec![
                        SidebarItem::new("home", "⌂", "Home"),
                        SidebarItem::new("inbox", "✉", "Inbox").badge(12),
                        SidebarItem::new("projects", "▣", "Projects").children(vec![
                            SidebarItem::new("p-alpha", "•", "Alpha"),
                            SidebarItem::new("p-beta", "•", "Beta").badge(3),
                        ]),
                    ]),
                    SidebarGroup::new("Account", vec![
                        SidebarItem::new("settings", "⚙", "Settings"),
                        SidebarItem::new("billing", "$", "Billing"),
                    ]),
                ])
        });
        let menubar = cx.new(|cx| {
            Menubar::new(cx)
                .menu("File", vec![
                    MenuItem::action("new", "New").shortcut("Ctrl+N"),
                    MenuItem::action("open", "Open...").shortcut("Ctrl+O"),
                    MenuItem::separator(),
                    MenuItem::action("save", "Save").shortcut("Ctrl+S"),
                ])
                .menu("Edit", vec![
                    MenuItem::action("undo", "Undo").shortcut("Ctrl+Z"),
                    MenuItem::action("copy", "Copy").shortcut("Ctrl+C"),
                    MenuItem::action("paste", "Paste").shortcut("Ctrl+V"),
                ])
                .menu("View", vec![MenuItem::action("zoom", "Zoom In").shortcut("Ctrl++")])
        });
        let stepper = cx.new(|_| {
            Stepper::new()
                .step_with("Account", "Your email")
                .step_with("Profile", "About you")
                .step_with("Confirm", "Review")
                .active_step(1)
        });
        let timeline = cx.new(|_| {
            Stepper::new()
                .vertical(true)
                .step_with("Order placed", "Mon 9:12")
                .step_with("Packed", "Mon 14:30")
                .step_with("Shipped", "Tue 08:05")
                .step_with("Delivered", "Expected Wed")
                .active_step(2)
        });
        let sortable = cx.new(|cx| {
            Sortable::new(cx)
                .item(SortItem::new("t0", "Ship v1").description("Pinned").disabled(true))
                .item(SortItem::new("t1", "Fix login bug").description("Blocks QA"))
                .item(SortItem::new("t2", "Write docs"))
                .item(SortItem::new("t3", "Refactor theme").description("Nice to have"))
        });
        let dropzone = cx.new(|cx| {
            let mut z = Dropzone::new().max_files(5);
            let files = [std::path::PathBuf::from("README.md"), std::path::PathBuf::from("docs/demo.png")];
            z.add_paths(&files, cx);
            z.set_progress(&files[1], 0.62, cx);
            z
        });

        let nav = cx.new(|cx| {
            NavigationMenu::new(cx)
                .menu(
                    "Getting started",
                    vec![
                        NavLink::new("intro", "Introduction").description("What Anvil UI is and why."),
                        NavLink::new("install", "Installation").description("Add the crate and call init."),
                        NavLink::new("theming", "Theming").description("Light, dark and custom tokens."),
                    ],
                )
                .menu(
                    "Components",
                    ["Button", "Input", "Stepper", "Carousel", "Menubar", "Sonner"]
                        .into_iter()
                        .map(|n| NavLink::new(n.to_lowercase(), n).description(format!("The {n} component.")))
                        .collect(),
                )
                .columns(2)
                .link("docs", "Docs")
                .link("github", "GitHub")
                .active("docs")
        });
        let qty_field = cx.new(|cx| Input::new(cx).label("Quantity"));
        let qty = cx.new(|cx| {
            let mut n = NumberInput::new(qty_field).min(0.).max(99.);
            n.set_value(Some(3.), cx);
            n
        });
        let stars = cx.new(|cx| Rating::new(cx).fractions(2).value(3.5));
        let card = cx.new(|cx| {
            HoverCard::new(cx)
                .trigger(|_, cx| {
                    div().text_color(Theme::of(cx).primary).underline().cursor_pointer().child("@anvil-gpui").into_any_element()
                })
                .content(|_, cx| {
                    div()
                        .flex()
                        .gap_3()
                        .child(Avatar::new("Anvil UI").size(avatar::Size::Lg))
                        .child(
                            div()
                                .flex()
                                .flex_col().flex_1().min_w_0()
                                .gap_1()
                                .child(div().font_weight(FontWeight::SEMIBOLD).child("@anvil-gpui"))
                                .child(div().text_sm().child("Beautiful, themeable components for GPUI."))
                                .child(div().text_xs().text_color(Theme::of(cx).muted).child("Joined December 2026")),
                        )
                        .into_any_element()
                })
        });

        let seg = cx.new(|cx| Segmented::new(cx).item("Day").item("Week").item("Month").item("Year").selected(1));
        let time = cx.new(|cx| TimePicker::new(cx).label("Meeting start").default_value(Some(Time::new(9, 30, 0))));
        let crop = cx.new(|_| {
            ImageCropper::new(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/demo-shell.png"), (1650, 975))
                .viewport(px(440.), px(240.))
                .aspect(16. / 9.)
                .zoom(1.4)
        });
        const JSON: &str = r#"{"users":[{"id":1,"name":"Ada Lovelace","role":"admin","tags":["math","engines"],"address":{"city":"London","zip":"W1"}},{"id":2,"name":"Grace Hopper","role":"editor","tags":["cobol"],"address":{"city":"Arlington","zip":null}}],"meta":{"page":1,"per_page":2,"total":61,"has_more":true}}"#;
        let json = cx.new(|_| JsonView::new(JSON).expect("valid demo JSON"));
        let t0 = add_days(Date::today(), -6);
        let d = move |n: i32| add_days(t0, n);
        let gantt = cx.new(|cx| {
            Gantt::new(cx).col_width(24.).tasks([
                GanttTask::new("research", "Research", d(0), d(4)).progress(1.),
                GanttTask::new("design", "Design", d(5), d(11)).progress(0.8).depends_on("research"),
                GanttTask::milestone("m1", "Design sign-off", d(12)).color(gpui::rgb(0xf5a524)).depends_on("design"),
                GanttTask::new("build", "Build", d(13), d(24)).progress(0.45).depends_on("m1"),
                GanttTask::new("docs", "Docs", d(15), d(21)).progress(0.2).color(gpui::rgb(0x17c964)),
            ])
        });
        let now = Date::today();
        let md = move |day: u8| Date::new(now.year, now.month, day);
        let month = cx.new(|cx| {
            MonthView::new(cx).week_start(WeekStart::Monday).max_pills(1).events(vec![
                MonthEvent::new("1", "Sprint planning", md(2)).color(chip::Color::Primary),
                MonthEvent::new("2", "Design review", md(9)),
                MonthEvent::new("3", "Release v0.2", md(16)).color(chip::Color::Danger),
                MonthEvent::new("5", "Retro", md(30)).color(chip::Color::Primary),
                MonthEvent::new("6", "Offsite", md(23)).color(chip::Color::Danger),
            ])
        });
        let graph = cx.new(|cx| {
            let mut g = NodeGraph::new(cx)
                .nodes(vec![
                    Node::new(1, "Load image", (0., 60.)).output("image").body("photo.png"),
                    Node::new(2, "Blur", (250., 0.)).input("image").output("image").body("radius 4px"),
                    Node::new(3, "Sharpen", (250., 130.)).input("image").output("image"),
                    Node::new(4, "Blend", (500., 50.)).input("a").input("b").output("out"),
                ])
                .edges([((1, 0), (2, 0)), ((1, 0), (3, 0)), ((2, 0), (4, 0)), ((3, 0), (4, 1))].map(|(from, to)| Edge { from, to }).to_vec());
            g.fit_to_view(cx);
            g
        });
        let chat = cx.new(|cx| {
            Chat::new(cx)
                .message(Role::User, "What can you render?")
                .message(Role::Assistant, "Replies are **markdown**:\n\n- lists and `code`\n- tables and links\n\n```rust\nchat.push_delta(id, \"hi\", cx);\n```\n")
        });
        cx.subscribe(&chat, |_, chat, e: &ChatEvent, cx| {
            if let ChatEvent::Send(text) = e {
                let reply = format!("You said: *{text}*");
                chat.update(cx, |c, cx| c.push_message(Role::Assistant, reply, cx));
            }
        })
        .detach();
        let donut = cx.new(|cx| {
            DonutChart::new(cx)
                .data(vec![("Direct".into(), 4210.), ("Search".into(), 3120.), ("Referral".into(), 1480.), ("Social".into(), 960.)])
                .center("9,770", "Visitors")
                .size(px(180.))
        });
        let hotkey = cx.new(|cx| HotkeyRecorder::new(cx).label("Open palette").default_value("ctrl-shift-p").description("Click, then press keys"));
        let tour = cx.new(|cx| {
            Tour::new(cx)
                .step(TourStep::new("graph", "Node graph", "Drag nodes by the header and wire their ports."))
                .step(TourStep::new("donut", "Donut chart", "Hover a slice to see its value."))
                .step(TourStep::new("hotkey", "Hotkey recorder", "Click and press a key combination."))
                .step(TourStep::new("chat", "Chat", "Send a message; Shift+Enter adds a line."))
        });
        let topics = cx.new(|cx| {
            TagsInput::new(cx)
                .label("Topics")
                .placeholder("Add a topic")
                .tags(["gpui", "rust"])
                .suggestions(["design", "desktop", "components", "themes", "zed"])
        });
        const NAMES: [&str; 6] = ["Ada", "Grace", "Linus", "Margaret", "Dennis", "Barbara"];
        let vlist = cx.new(|cx| {
            VirtualList::new(cx, 100_000, |i, _, _| {
                div()
                    .w_full()
                    .flex()
                    .justify_between()
                    .px_3()
                    .child(format!("#{i}  {}", NAMES[i % NAMES.len()]))
                    .child(format!("{}", (i * 7919) % 10_000))
                    .into_any_element()
            })
        });
        let term = cx.new(|cx| {
            let mut t = Terminal::new().title("cargo build");
            t.push("\x1b[1;32m   Compiling\x1b[0m gpui v0.3.0\n\x1b[1;32m   Compiling\x1b[0m anvil-ui v0.1.0\n\x1b[1;33mwarning\x1b[0m\x1b[1m: unused variable: `x`\x1b[0m\n\x1b[34m  -->\x1b[0m src/main.rs:4:9\n\x1b[1;32m    Finished\x1b[0m `dev` profile in 3.2s\n", cx);
            t
        });

        let activity = (0..26 * 7)
            .map(|i| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let r = (seed >> 33) as u32;
                let day = add_days(today, -i);
                let busy = if matches!(day.weekday(), 0 | 6) { 20 } else { 70 };
                (day, if r % 100 < busy { 1 + r % 12 } else { 0 })
            })
            .collect();
        let pane = |label: &'static str| {
            Panel::new(move |_, cx| {
                let theme = Theme::of(cx);
                div()
                    .size_full()
                    .bg(theme.surface)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(theme.muted)
                    .child(label)
                    .into_any_element()
            })
        };
        let inner = cx.new(|cx| {
            PanelGroup::new(cx)
                .vertical()
                .with_handle(true)
                .panel(pane("Editor").default_size(70.).min_size(20.))
                .panel(pane("Terminal").default_size(30.).min_size(10.))
        });
        let panels = cx.new(|cx| {
            PanelGroup::new(cx)
                .with_handle(true)
                .panel(pane("Files").default_size(22.).min_size(10.).max_size(40.))
                .panel(Panel::new(move |_, _| inner.clone().into_any_element()).default_size(78.))
        });
        cx.subscribe(&date, |_, _, _, cx| cx.notify()).detach();
        cx.subscribe(&slider, |_, _, _, cx| cx.notify()).detach();
        cx.subscribe(&select, |_, _, _, cx| cx.notify()).detach();

        Self {
            clicks: 0,
            agree: true,
            notify: false,
            open: false,
            name,
            email,
            inputs,
            page: 0,
            plan: Some(1),
            faq: vec![0],
            upload: 40.,
            last_action: "none yet".into(),
            slider,
            select,
            dropdown,
            toaster,
            tags: vec!["rust".into(), "gpui".into(), "desktop".into()],
            loaded: false,
            drawer: false,
            table_page: 1,
            row: None,
            pick: Some(0),
            bio,
            date,
            popover,
            cmd,
            last_cmd: "nothing yet".into(),
            animal,
            color,
            panels,
            focus: cx.focus_handle(),
            grid,
            board,
            tree,
            sonner,
            menu,
            stack,
            dates,
            slides,
            diff,
            sched,
            otp,
            activity,
            sidebar,
            menubar,
            stepper,
            timeline,
            sortable,
            dropzone,
            nav,
            qty,
            stars,
            card,
            seg,
            time,
            crop,
            json,
            term,
            gantt,
            month,
            topics,
            graph,
            chat,
            donut,
            hotkey,
            tour,
            vlist,
        }
    }
}

impl Demo {
    fn data_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let heading = |t: &'static str| div().text_xl().child(t);
        let me = cx.entity().downgrade();

        let mut chips = div().flex().flex_wrap().gap_2();
        for (i, tag) in self.tags.iter().enumerate() {
            let me = me.clone();
            chips = chips.child(
                Chip::new(SharedString::from(format!("tag-{tag}")), tag.clone())
                    .variant(chip::Variant::Flat)
                    .color(chip::Color::Primary)
                    .on_close(move |_, cx| {
                        me.update(cx, |this, cx| {
                            this.tags.remove(i);
                            cx.notify();
                        })
                        .ok();
                    }),
            );
        }

        let left = div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap_4()
            .child(heading("Content"))
            .child(Breadcrumbs::new("crumbs").item("Projects").item("anvil-ui").item("src"))
            .child(
                Alert::new("Build passed")
                    .description("All 32 components compiled.")
                    .color(alert::Color::Primary),
            )
            .child(chips)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_sm()
                    .text_color(theme.muted)
                    .child("Command palette")
                    .child(Kbd::new(["ctrl", "shift", "p"])),
            )
            .child(Link::new("repo", "Read the source").href("https://github.com/anvil-gpui/anvil-ui").external(true))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(Skeleton::new("sk-avatar").size(px(40.)).rounded_full().loaded(self.loaded).child(
                        Avatar::new("Ada Lovelace").color(avatar::Color::Primary),
                    ))
                    .child(
                        Skeleton::new("sk-text")
                            .w(px(160.))
                            .h(px(14.))
                            .loaded(self.loaded)
                            .child(div().text_sm().child("Ada Lovelace")),
                    ),
            )
            .child(
                Button::new("load", if self.loaded { "Show skeleton" } else { "Load profile" })
                    .size(Size::Sm)
                    .variant(Variant::Flat)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.loaded = !this.loaded;
                        cx.notify();
                    })),
            );

        let date = self.date.read(cx).date().map(|d| d.to_string()).unwrap_or("no date".into());
        let chars = self.bio.read(cx).text().chars().count();
        let middle = div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap_4()
            .child(heading("Forms"))
            .child(self.bio.clone())
            .child(self.date.clone())
            .child(div().text_sm().text_color(theme.muted).child(format!("{chars} characters · {date}")))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(self.popover.clone())
                    .child(Button::new("drawer", "Open drawer").variant(Variant::Bordered).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.drawer = true;
                            cx.notify();
                        },
                    ))),
            )
            .when(self.drawer, |d| {
                let close = cx.listener(|this, _: &(), _, cx| {
                    this.drawer = false;
                    cx.notify();
                });
                let close = std::rc::Rc::new(close);
                let (c1, c2) = (close.clone(), close);
                d.child(
                    Drawer::new("settings")
                        .title("Settings")
                        .on_close(move |w, cx| c1(&(), w, cx))
                        .child("Drawers slide in from any edge of the window.")
                        .footer(Button::new("close-drawer", "Done").color(Color::Primary).on_click(move |_, w, cx| c2(&(), w, cx))),
                )
            });

        let people = [
            ("Ada Lovelace", "Maintainer", "Active"),
            ("Alan Turing", "Reviewer", "Active"),
            ("Grace Hopper", "Contributor", "Away"),
            ("Edsger Dijkstra", "Contributor", "Active"),
            ("Barbara Liskov", "Reviewer", "Away"),
            ("Donald Knuth", "Contributor", "Active"),
        ];
        let per_page = 3;
        let start = (self.table_page - 1) * per_page;
        let mut t = Table::new("people")
            .column("Name")
            .column("Role")
            .column_width("Status", px(90.))
            .selection(table::Selection::Single)
            .selected(self.row)
            .on_row_click(cx.listener(|this, i: &usize, _, cx| {
                this.row = Some(*i);
                cx.notify();
            }));
        for (name, role, status) in people.iter().skip(start).take(per_page) {
            let badge = Badge::new(*status)
                .variant(badge::Variant::Dot)
                .color(if *status == "Active" { badge::Color::Primary } else { badge::Color::Default });
            t = t.row([div().child(*name).into_any_element(), div().child(*role).into_any_element(), badge.into_any_element()]);
        }

        let right = div()
            .w(px(420.))
            .flex()
            .flex_col()
            .gap_4()
            .child(heading("Data"))
            .child(t)
            .child(
                Pagination::new("people-pages")
                    .total(people.len().div_ceil(per_page))
                    .page(self.table_page)
                    .on_change(cx.listener(|this, p: &usize, _, cx| {
                        this.table_page = *p;
                        this.row = None;
                        cx.notify();
                    })),
            )
            .child(
                Listbox::new("theme-pick")
                    .section("Theme")
                    .item_with_description("Dark", "Black ground, light text")
                    .item_with_description("Light", "White ground, dark text")
                    .selection(listbox::Selection::Single)
                    .selected(self.pick)
                    .bordered_container(true)
                    .on_action(cx.listener(|this, i: &usize, _, cx| {
                        this.pick = Some(*i);
                        cx.notify();
                    })),
            );

        div().flex().gap_12().child(left).child(middle).child(right)
    }

    fn more_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let heading = |t: &'static str| div().text_xl().child(t);
        let slider = self.slider.read(cx).get_value();
        let framework = self.select.read(cx).selected_label().cloned().unwrap_or("nothing".into());

        let left = div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap_4()
            .child(heading("Display"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(Avatar::new("Ada Lovelace").color(avatar::Color::Primary))
                    .child(Avatar::new("Grace Hopper").bordered(true))
                    .child(
                        AvatarGroup::new()
                            .child(Avatar::new("Alan Turing").size(avatar::Size::Sm))
                            .child(Avatar::new("Edsger Dijkstra").size(avatar::Size::Sm))
                            .child(Avatar::new("Barbara Liskov").size(avatar::Size::Sm).color(avatar::Color::Danger)),
                    ),
            )
            .child(Divider::new().label("loading"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_6()
                    .child(Spinner::new("spin-a"))
                    .child(Spinner::new("spin-b").label("Syncing")),
            )
            .child(Progress::new().label("Uploading").value(self.upload).show_value(true))
            .child(Button::new("more", "Upload 10% more").size(Size::Sm).variant(Variant::Flat).on_click(
                cx.listener(|this, _, _, cx| {
                    this.upload = (this.upload + 10.) % 110.;
                    cx.notify();
                }),
            ))
            .child(Divider::new())
            .child(
                Button::new("toast", "Show a toast").color(Color::Primary).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.toaster.update(cx, |t, cx| {
                            t.push(
                                Toast::new("Saved")
                                    .description("Your changes are live.")
                                    .color(toast::Color::Primary),
                                cx,
                            )
                        });
                    },
                )),
            );

        let middle = div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap_4()
            .child(heading("Choose"))
            .child(
                RadioGroup::new("plan")
                    .label("Plan")
                    .option("Hobby")
                    .option("Pro")
                    .option("Team")
                    .selected(self.plan)
                    .on_change(cx.listener(|this, i: &usize, _, cx| {
                        this.plan = Some(*i);
                        cx.notify();
                    })),
            )
            .child(self.slider.clone())
            .child(self.select.clone())
            .child(self.dropdown.clone())
            .child(div().text_sm().text_color(theme.muted).child(format!(
                "Volume {slider:.0} · {framework} · last action: {}",
                self.last_action
            )));

        let right = div().w(px(380.)).flex().flex_col().gap_4().child(heading("Reveal")).child(
            Accordion::new("faq")
                .variant(anvil_ui::accordion::Variant::Splitted)
                .item("Is it native?", div().child("Yes. GPUI draws every pixel on the GPU."))
                .item("Does it theme?", div().child("Every component reads one Theme global."))
                .item("Is it free?", div().child("MIT or Apache-2.0, your choice."))
                .expanded(self.faq.clone())
                .on_toggle(cx.listener(|this, i: &usize, _, cx| {
                    if let Some(p) = this.faq.iter().position(|x| x == i) {
                        this.faq.remove(p);
                    } else {
                        this.faq.push(*i);
                    }
                    cx.notify();
                })),
        );

        div().flex().gap_12().child(left).child(middle).child(right)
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

        let tabs = Tabs::new("pages").tab("Basics").tab("More").tab("Data").tab("Flagship").tab("Boards").tab("Content").tab("Docs").tab("Planner").tab("App shell").tab("Site").tab("Tools").tab("Planning").tab("Studio").selected(self.page).on_change(cx.listener(
            |this, i: &usize, _, cx| {
                this.page = *i;
                cx.notify();
            },
        ));

        let page = if self.page == 0 {
            div().flex().gap_12().child(buttons).child(inputs).child(more).into_any_element()
        } else if self.page == 1 {
            self.more_page(cx).into_any_element()
        } else if self.page == 2 {
            self.data_page(cx).into_any_element()
        } else if self.page == 3 {
            self.flagship_page(cx).into_any_element()
        } else if self.page == 4 {
            self.boards_page(cx).into_any_element()
        } else if self.page == 5 {
            self.content_page(cx).into_any_element()
        } else if self.page == 6 {
            self.docs_page().into_any_element()
        } else if self.page == 7 {
            self.planner_page().into_any_element()
        } else if self.page == 8 {
            self.shell_page().into_any_element()
        } else if self.page == 9 {
            self.site_page(cx).into_any_element()
        } else if self.page == 10 {
            self.tools_page().into_any_element()
        } else if self.page == 11 {
            self.planning_page().into_any_element()
        } else {
            self.studio_page(cx).into_any_element()
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_6()
            .p_8()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(tabs)
            .child(div().flex_1().min_h_0().child(page))
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &TogglePalette, w, cx| this.cmd.update(cx, |c, cx| c.toggle(w, cx))))
            .child(self.toaster.clone())
            .child(self.cmd.clone())
            .child(self.sonner.clone())
    }
}

fn main() {
    application().run(|cx: &mut App| {
        anvil_ui::init(cx);
        cx.bind_keys([gpui::KeyBinding::new(TOGGLE_KEY, TogglePalette, None)]);
        cx.set_global(Theme::dark());
        let bounds = Bounds::centered(None, size(px(1320.), px(780.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let demo = cx.new(Demo::new);
                let focus = demo.read(cx).focus.clone();
                focus.focus(window, cx);
                demo
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
