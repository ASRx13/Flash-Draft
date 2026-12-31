use super::*;
const TABS: [&str; 10] = [
    "Home",
    "File",
    "Edit",
    "View",
    "Format",
    "Insert",
    "Document",
    "Tools",
    "Production",
    "Help",
];
pub(crate) fn groups(i: usize) -> &'static [(&'static str, &'static [&'static str])] {
    match i {
        0 => &[
            ("Proofing", &["Spelling", "Assistant"]),
            ("Clipboard", &["Paste", "Cut", "Copy"]),
            (
                "Font",
                &[
                    "Bold",
                    "Italic",
                    "Underline",
                    "Highlight",
                    "Caps",
                    "Strikeout",
                ],
            ),
            ("Insert", &["ScriptNote", "Title Page"]),
            ("Script Elements", &["Element"]),
            (
                "Views",
                &["Script", "Scenes", "Cards", "Beats", "Outline", "Navigator"],
            ),
            ("Split", &["Split", "Unsplit"]),
        ],
        1 => &[
            (
                "Document",
                &["Start Center", "New", "Open", "Save", "Save As", "History"],
            ),
            (
                "Export",
                &["PDF", "FDX", "FDXT", "Fountain", "TXT", "Preview", "Print"],
            ),
            ("Application", &["Preferences", "Quit"]),
        ],
        2 => &[
            ("History", &["Undo", "Redo"]),
            ("Clipboard", &["Cut", "Copy", "Paste", "Select All"]),
            ("Search", &["Find", "Go to", "Rename", "Compare"]),
        ],
        3 => &[
            (
                "Workspace",
                &["Script", "Scenes", "Cards", "Beats", "Outline", "Navigator"],
            ),
            (
                "Display",
                &["Night", "Focus", "Zoom In", "Zoom Out", "100%"],
            ),
            ("Split view", &["Vertical", "Horizontal", "Swap", "Unsplit"]),
        ],
        4 => &[
            (
                "Style",
                &[
                    "Bold",
                    "Italic",
                    "Underline",
                    "Strikeout",
                    "Highlight",
                    "Caps",
                ],
            ),
            ("Paragraph", &["Element"]),
            ("Customize", &["Settings"]),
            ("Dialogue", &["Alternate", "Continued"]),
            ("Review", &["Assistant"]),
        ],
        5 => &[
            (
                "Script",
                &["Add Scene", "ScriptNote", "Alternate", "Tag", "Add Beat"],
            ),
            (
                "Structure",
                &[
                    "Outline 1",
                    "Outline 2",
                    "Outline 3",
                    "Outline 4",
                    "Outline Body",
                ],
            ),
        ],
        6 => &[
            (
                "Setup",
                &["Page Setup", "Title Page", "Numbering", "Continued"],
            ),
            ("Navigation", &["Navigator", "Outline", "Go to"]),
            ("Review", &["Compare", "Assistant", "Reports"]),
        ],
        7 => &[
            (
                "Writing",
                &[
                    "Spelling",
                    "Assistant",
                    "Find",
                    "Rename",
                    "Sprint",
                    "Read",
                    "Stop",
                ],
            ),
            (
                "Reports",
                &[
                    "Reports",
                    "Cast",
                    "Locations",
                    "Notes",
                    "Tags",
                    "Statistics",
                ],
            ),
            ("Review", &["Compare", "Collaborate"]),
        ],
        8 => &[
            (
                "Revisions",
                &["Revisions", "Track", "Previous", "Next", "Clear Marks"],
            ),
            (
                "Breakdown",
                &["Lock Pages", "Numbering", "Tag", "Tags", "Reports"],
            ),
            ("Review", &["Compare", "Collaborate"]),
        ],
        _ => &[(
            "Flash Draft",
            &["Tutorial", "Shortcuts", "Example", "Preferences", "About"],
        )],
    }
}
fn glyph(s: &str) -> char {
    char::from_u32(match s {
        "Tutorial" => 0xe8f1,
        "Page Setup" | "Preferences" | "Settings" => 0xe713,
        "PDF" => 0xea90,
        "Preview" => 0xe890,
        "History" => 0xe81c,
        "Lock Pages" => 0xe72e,
        "Start Center" => 0xe80f,
        "Open" => 0xe8e5,
        "New" => 0xe710,
        "Save" => 0xe74e,
        "Save As" => 0xe792,
        "Print" => 0xe749,
        "Copy" => 0xe8c8,
        "Paste" => 0xe77f,
        "Cut" => 0xe8c6,
        "Find" => 0xe721,
        "Undo" => 0xe7a7,
        "Redo" => 0xe7a6,
        "ScriptNote" | "Notes" => 0xe90a,
        "Title Page" | "Script" => 0xe8a5,
        "Scenes" => 0xe8fd,
        "Cards" => 0xe80a,
        "Beats" | "Add Beat" => 0xe8a9,
        "Outline" => 0xe8fd,
        "Navigator" => 0xe700,
        "Night" => 0xe708,
        "Focus" => 0xe740,
        "Spelling" => 0xe8aa,
        "Assistant" => 0xe9d5,
        "Unsplit" => 0xe739,
        "Split" | "Vertical" => 0xe89f,
        "Horizontal" => 0xe8a0,
        "Swap" => 0xe8ab,
        "Collaborate" | "Cast" => 0xe716,
        "Revisions" | "Alternate" | "Rename" => 0xe70f,
        "Track" | "Read" => 0xe768,
        "Stop" => 0xe71a,
        "Sprint" => 0xe916,
        "Reports" | "Statistics" => 0xe9d2,
        "Locations" => 0xe707,
        "Compare" => 0xe8ab,
        "Zoom In" => 0xe8a3,
        "Zoom Out" => 0xe71f,
        "Tag" | "Tags" => 0xe8ec,
        "Previous" => 0xe76b,
        "Next" => 0xe76c,
        "Quit" | "Clear Marks" => 0xe711,
        "Help" | "About" | "Shortcuts" => 0xe897,
        "Add Scene" => 0xe710,
        "FDX" | "FDXT" | "TXT" | "Fountain" => 0xe898,
        "Numbering" => 0xe8fd,
        _ => 0xe8a5,
    })
    .unwrap()
}
fn icon(s: &str, n: f32) -> RichText {
    RichText::new(glyph(s)).font(font("Icon", n))
}
fn tool(ui: &mut Ui, t: &str, on: bool, c: Color32) -> bool {
    let label = match t {
        "Cards" => "Index Cards",
        "Beats" => "Beat Board",
        "Scenes" => "Scene View",
        "Assistant" => "Format Check",
        "Split" => "Split View",
        _ => t,
    };
    let w = (label.len() as f32 * 6.3 + 10.).max(46.);
    let (r, res) = ui.allocate_exact_size(vec2(w, 57.), Sense::click());
    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new(("tour", t)), r));
    let res = res.on_hover_text(match t {
        "History" => "Browse saved drafts and recover scenes",
        "PDF" => "Export a PDF directly",
        "Preview" => "Preview pages before printing",
        "Preferences" => "Personalize the editor and recovery settings",
        "Lock Pages" => "Keep existing page numbers while editing",
        "Navigator" => "Show scenes, cast, notes and outline",
        "Beats" => "Plan and connect story beats",
        "Cards" => "Drag cards to reorder scenes",
        "Assistant" => "Review seven screenplay formatting rules",
        "Settings" => "Change element margins and Enter behavior",
        "ScriptNote" => "Edit notes on this paragraph (Ctrl+M)",
        "Revisions" => "Manage sets, marks and page colors",
        "Spelling" => "Check the script using Windows spelling (F7)",
        "Collaborate" => "Review messages in a shared folder",
        "Read" => "Read selected text or continue from the current paragraph",
        "Split" => "Show the same draft in two independent scroll panes",
        "FDXT" => "Export a screenplay template",
        "TXT" => "Export plain text or the active report",
        _ => t,
    });
    if on || res.hovered() {
        ui.painter().rect_filled(
            r.shrink(1.),
            3,
            if ui.visuals().dark_mode {
                rgb([46, 75, 104])
            } else {
                rgb([212, 231, 251])
            },
        );
    }
    ui.painter().text(
        r.center_top() + vec2(0., 6.),
        Align2::CENTER_TOP,
        glyph(t),
        font("Icon", 23.),
        c,
    );
    ui.painter().text(
        r.center_bottom() - vec2(0., 4.),
        Align2::CENTER_BOTTOM,
        label,
        font("UI", 12.5),
        ui.visuals().strong_text_color(),
    );
    res.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
impl Studio {
    pub fn act(&mut self, a: &str) {
        if self.tour.is_some() {
            return;
        }
        self.smart.clear();
        match a {
            "Start Center" | "Short Film" | "Television" => self.request(a),
            "Preferences" => {
                self.draft_settings = self.store.prefs.clone();
                self.panel(a)
            }
            "Collaborate" => {
                self.panel(a);
                self.review.active = true;
                self.review.last = None;
                self.review.unread = false;
            }
            "Tutorial" => self.start_tour(),
            "History" => {
                self.store.versions();
                self.panel(a)
            }
            "Preview" => {
                self.proof = true;
                self.preview_page = 0
            }
            "Page Setup" => {
                self.record(false);
                self.panel(a)
            }
            "Lock Pages" => self.panel("Page locking"),
            "Clear Marks" => self.panel("Clear revision marks?"),
            "New" | "Open" | "Example" | "Quit" => {
                self.incoming = None;
                self.request(a)
            }
            "Save" | "Save As" => {
                self.save("flash", a == "Save As");
            }
            "FDX" | "Fountain" | "PDF" | "TXT" | "FDXT" => {
                self.save(&a.to_lowercase(), true);
            }
            "Print" => {
                let r = if self.view == View::Reports {
                    Some(self.report_text())
                } else {
                    None
                };
                if let Err(e) = print::send(&self.doc, &self.layout, r) {
                    self.notice = e.to_string()
                }
            }
            "Undo" | "Redo" => self.history(a == "Undo"),
            "Select All" => {
                self.anchor = (0, 0);
                self.cur = (
                    self.doc.paragraphs.len() - 1,
                    self.doc.paragraphs.last().unwrap().len(),
                )
            }
            "Cut" | "Copy" | "Paste" => self.clipboard(a),
            "Bold" | "Italic" | "Underline" | "Strikeout" | "Highlight" => self.toggle(a),
            "Caps" => {
                self.record(false);
                let (lo, hi) = self.range();
                for i in lo.0..=hi.0 {
                    let p = &mut self.doc.paragraphs[i];
                    if p.text == p.text.to_ascii_uppercase() {
                        p.text.make_ascii_lowercase()
                    } else {
                        p.text.make_ascii_uppercase()
                    }
                    self.doc.mark(i)
                }
                self.changed()
            }
            "Dual" => {
                let mut i = self.cur.0;
                while i > 0 && matches!(self.doc.paragraphs[i].k(), 4 | 5) {
                    i -= 1
                }
                if i > 0
                    && self.doc.paragraphs[i].k() == 3
                    && matches!(self.doc.paragraphs[i - 1].k(), 4 | 5)
                {
                    self.record(false);
                    let p = &mut self.doc.paragraphs[i];
                    p.dual = !p.dual;
                    self.changed()
                } else {
                    self.notice = "Select the second of two consecutive speeches.".into()
                }
            }
            "Add Scene" => {
                self.record(false);
                self.doc.paragraphs.push(P::new(1, ""));
                self.jump(self.doc.paragraphs.len() - 1);
                self.changed()
            }
            "Add Beat" => {
                self.record(false);
                let i = self.doc.beats.len();
                self.doc.beats.push(Beat {
                    title: "New beat".into(),
                    x: 28. + (i % 4) as f32 * 268.,
                    y: 74. + (i / 4) as f32 * 200.,
                    ..Default::default()
                });
                self.view = View::Beats;
                self.panel.beat = i;
                self.changed();
                self.panel("Edit beat")
            }
            "Script" => self.view = View::Script,
            "Beats" => self.view = View::Beats,
            "Cards" => self.view = View::Cards,
            "Scenes" => self.view = View::Scenes,
            "Navigator" => {
                self.nav = !self.nav;
                self.view = View::Script
            }
            "Outline" => {
                self.nav_tab = 3;
                self.nav = true;
                self.view = View::Script;
                self.filter.clear()
            }
            "Vertical" | "Split" | "Horizontal" | "Unsplit" | "Swap" => {
                self.view = View::Script;
                match a {
                    "Swap" => self.swap = !self.swap,
                    "Unsplit" => self.split = 0,
                    "Horizontal" => self.split = 2,
                    _ => self.split = 1,
                }
            }
            "Night" => {
                self.dark = !self.dark;
                self.store.prefs.theme = if self.dark { 2 } else { 1 };
                self.persist()
            }
            "Focus" => self.focus = !self.focus,
            "Zoom In" | "Zoom Out" | "100%" => {
                let z = if self.view == View::Beats {
                    &mut self.board_zoom
                } else {
                    &mut self.zoom
                };
                *z = match a {
                    "Zoom In" => (*z + 0.1).min(2.),
                    "Zoom Out" => (*z - 0.1).max(0.45),
                    _ => 1.,
                };
            }
            "Track" | "Continued" | "Next" | "Previous" => {
                self.record(false);
                let d = &mut self.doc;
                match a {
                    "Track" => d.tracking = !d.tracking,
                    "Continued" => d.automatic_continued = !d.automatic_continued,
                    _ => {
                        let j = d
                            .sets
                            .iter()
                            .position(|s| s.name == d.active_set)
                            .unwrap_or(0);
                        let n = d.sets.len();
                        d.active_set = d.sets[(j + if a == "Next" { 1 } else { n - 1 }) % n]
                            .name
                            .clone()
                    }
                }
                self.changed()
            }
            "Compare" => {
                if let Some(p) = pick_file() {
                    match files::load(&p) {
                        Ok(other) => {
                            let mut old = std::collections::BTreeMap::new();
                            for p in &other.paragraphs {
                                *old.entry((&p.kind, &p.text)).or_insert(0usize) += 1
                            }
                            let mut s = String::new();
                            for p in &self.doc.paragraphs {
                                let count = old.entry((&p.kind, &p.text)).or_default();
                                if *count == 0 {
                                    s += &format!("+ {}\n", p.text)
                                } else {
                                    *count -= 1
                                }
                            }
                            for ((_, t), count) in old {
                                for _ in 0..count {
                                    s += &format!("− {t}\n")
                                }
                            }
                            self.panel.compare = if s.is_empty() {
                                "No text differences.".into()
                            } else {
                                s
                            };
                            self.panel("Compare")
                        }
                        Err(e) => self.notice = e.to_string(),
                    }
                }
            }
            "Find" => {
                let (a, b) = self.range();
                if a != b {
                    self.panel.find = self.doc.selection(a, b)
                }
                self.panel("Find")
            }
            "Rename" => {
                self.panel.find = self.p().name();
                self.panel.replace.clear();
                self.panel(a)
            }
            "Go to" => {
                self.panel.find =
                    self.layout.labels[self.layout.lines[self.layout.at(self.cur)].page].clone();
                self.panel(a)
            }
            "Spelling" => {
                self.spell = Default::default();
                self.check_words((0, 0));
                self.panel(a)
            }
            "Settings" => {
                self.record(false);
                self.panel.element = self.p().k().min(10);
                self.panel("Element settings")
            }
            "Read" => self.speak(),
            "Stop" => self.stop(),
            _ if REPORTS.contains(&a) && !K.contains(&a) => {
                self.report = REPORTS.iter().position(|s| s == &a).unwrap();
                self.view = View::Reports
            }
            _ if K.contains(&a) => {
                self.view = View::Script;
                self.kind(K.iter().position(|s| s == &a).unwrap())
            }
            _ => {
                if matches!(
                    a,
                    "ScriptNote"
                        | "Alternate"
                        | "Tag"
                        | "Numbering"
                        | "Revisions"
                        | "Title Page"
                        | "Edit beat"
                        | "Scene details"
                ) {
                    self.record(false)
                }
                self.panel(a)
            }
        }
    }
    pub fn ribbon(&mut self, ctx: &Context) {
        let bg = if self.dark {
            rgb([40, 43, 50])
        } else {
            rgb([245, 247, 250])
        };
        let band = if self.dark {
            rgb([55, 62, 75])
        } else {
            rgb([215, 226, 238])
        };
        let mut cmd = None;
        TopBottomPanel::top("ribbon").exact_height(136.).frame(Frame::NONE.fill(bg)).show(ctx, |ui| {
            if self.tour.is_some() {
                ui.disable()
            }
            ui.spacing_mut().item_spacing = vec2(2., 0.);
            ui.horizontal(|ui| {
                ui.set_height(29.);
                ui.add_space(8.);
                ui.image((self.badge.id(), vec2(24., 24.)));
                ui.add_space(6.);
                for t in ["Save", "Undo", "Redo"] {
                    if ui.add(Button::new(icon(t, 15.)).frame(false)).on_hover_text(t).clicked() {
                        cmd = Some(t)
                    }
                }
                let rect = ui.max_rect();
                if rect.width() > 710. {
                    ui.painter().text(
                        pos2(rect.center().x - 48., rect.center().y),
                        Align2::CENTER_CENTER,
                        format!("{}{}   —   Flash Draft", self.doc.title.chars().take(28).collect::<String>(), if self.dirty { " *" } else { "" }),
                        font("Semibold", 14.),
                        ui.visuals().strong_text_color(),
                    );
                }
                ui.with_layout(eg::Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(9.);
                    if ui.button(icon("Night", 15.)).on_hover_text("Night mode").clicked() {
                        cmd = Some("Night")
                    }
                    if ui.button(icon("Preferences", 15.)).on_hover_text("Preferences").clicked() {
                        cmd = Some("Preferences")
                    }
                    let label=if self.review.updated{"New draft"}else if self.review.unread{"New comments"}else if self.review.writer.is_some(){"Writing • Review"}else{"Collaborate"};
                    let review = ui.button(label).on_hover_text("Share feedback and hand off writing");
                    ctx.data_mut(|d| d.insert_temp(Id::new(("tour", "Collaborate")), review.rect));
                    if review.clicked() {
                        cmd = Some("Collaborate")
                    }
                    if ui.button(" Sprint ").clicked() {
                        cmd = Some("Sprint")
                    }
                });
            });
            ScrollArea::horizontal().id_salt("ribbon-tabs").scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(28.);
                    ui.add_space(4.);
                    for (i, t) in TABS.iter().enumerate() {
                        let r = ui.add_sized(
                            [t.len() as f32 * 7. + 24., 27.],
                            Button::new(RichText::new(*t).font(font(if i == self.tab { "Semibold" } else { "UI" }, 14.))).frame(false).selected(self.tab == i),
                        );
                        if self.tab == i {
                            ui.painter().line_segment([r.rect.left_bottom(), r.rect.right_bottom()], (2., ACCENT));
                        }
                        if r.clicked() {
                            self.tab = i
                        }
                    }
                });
            });
            let line = ui.cursor().top();
            ui.painter().hline(ui.max_rect().x_range(), line, (1., band));
            ScrollArea::horizontal().id_salt(("ribbon-tools", self.tab, self.tour.as_ref().map(|t| t.step))).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(3.);
                    for (idx, (title, items)) in groups(self.tab).iter().enumerate() {
                        let out = ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.set_height(58.);
                                ui.spacing_mut().item_spacing.x = 1.;
                                if *title == "Font" {
                                    ui.vertical(|ui| {
                                        for row in items.chunks(3) {
                                            ui.horizontal(|ui| {
                                                for &t in row {
                                                    let label = match t {
                                                        "Bold" => "B",
                                                        "Italic" => "I",
                                                        "Underline" => "U",
                                                        "Strikeout" => "S",
                                                        "Caps" => "Aa",
                                                        _ => "▰",
                                                    };
                                                    let mut txt = RichText::new(label).size(16.).strong();
                                                    match t {
                                                        "Italic" => txt = txt.italics(),
                                                        "Underline" => txt = txt.underline(),
                                                        "Strikeout" => txt = txt.strikethrough(),
                                                        "Highlight" => txt = RichText::new("A").strong().background_color(rgb([255, 236, 117])).color(Color32::BLACK),
                                                        _ => {}
                                                    }
                                                    if ui.add_sized([29., 26.], Button::new(txt).frame(false).selected(self.p().fmt(self.cur.1).contains(t))).on_hover_text(t).clicked() {
                                                        cmd = Some(t)
                                                    }
                                                }
                                            });
                                        }
                                    });
                                } else if items[0] == "Element" {
                                    ui.vertical(|ui| {
                                        ui.add_space(3.);
                                        let picker = ComboBox::from_id_salt("kind").selected_text(&self.p().kind).width(142.).show_ui(ui, |ui| {
                                            for k in K {
                                                if ui.selectable_label(self.p().kind == k, k).clicked() {
                                                    cmd = Some(k)
                                                }
                                            }
                                        });
                                        ui.ctx().data_mut(|d| d.insert_temp(Id::new(("tour", "Element")), picker.response.rect));
                                        picker.response.on_hover_text("Choose a paragraph type, or use Ctrl+0 through Ctrl+9");
                                        ui.add_space(2.);
                                        let mut v = self.p().dual;
                                        if ui.checkbox(&mut v, "Dual Dialogue").changed() {
                                            cmd = Some("Dual")
                                        }
                                    });
                                } else {
                                    for &t in *items {
                                        let on = match t {
                                            "Script" => self.view == View::Script,
                                            "Beats" => self.view == View::Beats,
                                            "Cards" => self.view == View::Cards,
                                            "Scenes" => self.view == View::Scenes,
                                            "Navigator" => self.nav && self.view == View::Script,
                                            "Track" => self.doc.tracking,
                                            "Continued" => self.doc.automatic_continued,
                                            "Night" => self.dark,
                                            _ => false,
                                        };
                                        let color = if self.dark {
                                            rgb([157, 201, 255])
                                        } else {
                                            rgb([[177, 74, 80], [39, 109, 171], [127, 80, 161], [24, 125, 120], [54, 112, 170], [73, 99, 172], [57, 126, 138]][idx % 7])
                                        };
                                        if tool(ui, t, on, color) {
                                            cmd = Some(t)
                                        }
                                    }
                                }
                            });
                        });
                        let r = out.response.rect;
                        if *title == "Script Elements" {
                            ctx.data_mut(|d| d.insert_temp(Id::new(("tour", "Element")), r));
                        }
                        let strip = Rect::from_min_size(r.left_bottom(), vec2(r.width(), 19.));
                        ui.painter().rect_filled(strip, 0, band);
                        ui.painter().text(strip.center(), Align2::CENTER_CENTER, *title, font("UI", 12.), ui.visuals().strong_text_color());
                        ui.painter().vline(r.right(), r.y_range(), (1., band));
                        ui.add_space(2.);
                    }
                });
                if let Some(t) = &self.tour {
                    let key = welcome::STEPS[t.step].0;
                    if key != "Collaborate"
                        && let Some(rect) = ui.ctx().data(|d| d.get_temp::<Rect>(Id::new(("tour", key))))
                        && !ui.clip_rect().contains_rect(rect)
                    {
                        ui.scroll_to_rect(rect, Some(Align::Center));
                    }
                }
            });
        });
        if let Some(t) = cmd {
            self.act(t)
        }
    }
    pub fn status(&mut self, ctx: &Context) {
        TopBottomPanel::bottom("status")
            .exact_height(29.)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if self.tour.is_some() {
                        ui.disable()
                    }
                    let page =
                        &self.layout.labels[self.layout.lines[self.layout.at(self.cur)].page];
                    let scenes = self.layout.scenes.len();
                    let words = self.layout.words;
                    let plural = |n| if n == 1 { "" } else { "s" };
                    ui.label(format!(
                        "Page {page} of {}     •     {scenes} scene{}     •     {words} word{}",
                        self.layout.pages,
                        plural(scenes),
                        plural(words)
                    ));
                    ui.separator();
                    if !self.store.warning.is_empty() {
                        if ui.small_button("⚠  Dismiss").clicked() {
                            self.store.warning.clear()
                        }
                        ui.add(Label::new(&self.store.warning).truncate())
                            .on_hover_text(&self.store.warning);
                    } else if self.notice.is_empty() {
                        if self.store.session.is_none() {
                            ui.label("Recovery unavailable");
                        } else if self.doc.tracking {
                            ui.label(format!("Revisions • {}", self.doc.active_set));
                        } else {
                            ui.label(if self.dirty { "Unsaved" } else { "Ready" });
                        }
                    } else {
                        ui.add(Label::new(&self.notice).truncate())
                            .on_hover_text(&self.notice);
                    }
                    ui.with_layout(eg::Layout::right_to_left(Align::Center), |ui| {
                        for (label, t) in [
                            ("+".into(), "Zoom In"),
                            (
                                format!(
                                    "{:.0}%",
                                    100. * if self.view == View::Beats {
                                        self.board_zoom
                                    } else {
                                        self.zoom
                                    }
                                ),
                                "100%",
                            ),
                            ("−".into(), "Zoom Out"),
                        ] {
                            if ui.button(label).clicked() {
                                self.act(t)
                            }
                        }
                        if self.focus && ui.button("Exit focus").clicked() {
                            self.focus = false
                        }
                        if let Some(end) = self.timer {
                            let t = end.saturating_duration_since(Instant::now()).as_secs();
                            if t == 0 {
                                self.timer = None;
                                self.notice = "Writing sprint complete!".into()
                            }
                            ui.label(format!("Sprint {:02}:{:02}", t / 60, t % 60));
                        }
                        if self.view != View::Script {
                            if ui.button("Back to Script").clicked() {
                                self.view = View::Script
                            }
                        } else if self.notice.is_empty() {
                            ui.label(format!(
                                "Enter   {}",
                                K[self.doc.elements[self.p().k()].next]
                            ));
                        }
                    });
                });
            });
    }
    pub fn navigator(&mut self, ctx: &Context) {
        SidePanel::left("navigator")
            .default_width(239.)
            .width_range(221.0..=400.)
            .show(ctx, |ui| {
                if self.tour.is_some() {
                    ui.disable()
                }
                ui.add_space(6.);
                ui.horizontal(|ui| {
                    ui.label(bold("Navigator"));
                    ui.with_layout(eg::Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("×").clicked() {
                            self.nav = false
                        }
                    });
                });
                ui.spacing_mut().item_spacing.x = 2.;
                ui.horizontal(|ui| {
                    for (i, n) in ["Scenes", "Cast", "Notes", "Outline"].iter().enumerate() {
                        if ui.selectable_label(self.nav_tab == i, *n).clicked() {
                            self.nav_tab = i;
                            self.filter.clear()
                        }
                    }
                });
                ui.add(
                    TextEdit::singleline(&mut self.filter)
                        .hint_text("Filter…")
                        .desired_width(f32::INFINITY),
                );
                ui.separator();
                let mut rows = vec![];
                let mut go = None;
                if self.nav_tab == 1 {
                    for (name, &(i, n, w)) in &self.layout.cast {
                        rows.push((i, name.clone(), format!("{n} cues    {w} words")))
                    }
                } else if self.nav_tab == 0 {
                    for &i in &self.layout.scenes {
                        let p = &self.doc.paragraphs[i];
                        rows.push((
                            i,
                            p.shown(),
                            if p.summary.is_empty() {
                                format!("Scene {}", rows.len() + 1)
                            } else {
                                p.summary.clone()
                            },
                        ));
                    }
                } else {
                    for (i, p) in self.doc.paragraphs.iter().enumerate() {
                        match self.nav_tab {
                            2 if p.notes().next().is_some() => {
                                rows.push((i, p.notes().next().unwrap().clone(), p.text.clone()))
                            }
                            3 if p.k() >= 11 => rows.push((i, p.text.clone(), p.kind.clone())),
                            _ => {}
                        }
                    }
                }
                let current = rows.iter().rev().find(|r| r.0 <= self.cur.0).map(|r| r.0);
                let q = self.filter.to_lowercase();
                if !q.is_empty() {
                    rows.retain(|(_, title, sub)| {
                        format!("{title} {sub}").to_lowercase().contains(&q)
                    });
                }
                ScrollArea::vertical()
                    .id_salt(("navigator", self.nav_tab))
                    .max_height(ui.available_height() - 39.)
                    .auto_shrink([false, false])
                    .show_rows(ui, 52., rows.len(), |ui, range| {
                        for n in range {
                            let (i, title, sub) = &rows[n];
                            let (r, res) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 52.),
                                Sense::click(),
                            );
                            let active = Some(*i) == current;
                            if active || res.hovered() {
                                ui.painter().rect_filled(
                                    r,
                                    3,
                                    ui.visuals().selection.bg_fill.gamma_multiply(if active {
                                        0.42
                                    } else {
                                        0.2
                                    }),
                                );
                            }
                            let p = ui.painter_at(r.shrink2(vec2(0., 1.)));
                            p.rect_filled(
                                Rect::from_min_size(r.min + vec2(1., 6.), vec2(3., 40.)),
                                1,
                                rgb(COLORS[n % 9]),
                            );
                            if !ui.is_rect_visible(r) {
                                continue;
                            }
                            let shorten = |s: &str, f: FontId| {
                                let mut v = s.chars().take(65).collect::<String>();
                                let w = r.width() - 45.;
                                if p.layout_no_wrap(v.clone(), f.clone(), Color32::BLACK)
                                    .size()
                                    .x
                                    > w
                                {
                                    let mut len = v.chars().count().min(50);
                                    while len > 1 {
                                        v = s.chars().take(len).collect::<String>() + "…";
                                        if p.layout_no_wrap(v.clone(), f.clone(), Color32::BLACK)
                                            .size()
                                            .x
                                            <= w
                                        {
                                            break;
                                        }
                                        len -= 1;
                                    }
                                }
                                v
                            };
                            let text = p.with_clip_rect(
                                r.shrink2(vec2(9., 0.))
                                    .intersect(p.clip_rect())
                                    .shrink2(vec2(11., 0.)),
                            );
                            text.text(
                                r.min + vec2(20., 5.),
                                Align2::LEFT_TOP,
                                shorten(
                                    if title.is_empty() { "Untitled" } else { title },
                                    font("Semibold", 13.),
                                ),
                                font("Semibold", 13.),
                                ui.visuals().strong_text_color(),
                            );
                            text.text(
                                r.min + vec2(20., 27.),
                                Align2::LEFT_TOP,
                                shorten(sub, font("UI", 12.)),
                                font("UI", 12.),
                                ui.visuals().text_color(),
                            );
                            p.text(
                                r.right_top() + vec2(-3., 7.),
                                Align2::RIGHT_TOP,
                                &self.layout.labels[self.layout.page(*i) - 1],
                                font("UI", 11.),
                                ui.visuals().text_color(),
                            );
                            if res.on_hover_text(sub).clicked() {
                                go = Some(*i)
                            }
                        }
                    });
                if ui
                    .add_sized([ui.available_width(), 28.], Button::new("+   Add scene"))
                    .clicked()
                {
                    self.act("Add Scene")
                }
                if let Some(i) = go {
                    self.jump(i);
                    if self.nav_tab == 2 {
                        self.act("ScriptNote")
                    }
                }
            });
    }
}
pub const REPORTS: [&str; 8] = [
    "Reports",
    "Cast",
    "Character",
    "Scenes",
    "Locations",
    "Notes",
    "Tags",
    "Statistics",
];
