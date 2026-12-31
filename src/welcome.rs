use super::*;
use storage::Preferences;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start {
    Splash,
    Welcome,
    Home,
    Writing,
}
pub struct Tour {
    pub step: usize,
    pub tried: bool,
    pub doc: Doc,
    cur: Pos,
    anchor: Pos,
    tab: usize,
    view: View,
    nav: bool,
    nav_tab: usize,
    split: usize,
    focus: bool,
    origin: Start,
    notice: String,
    filter: String,
    scroll: bool,
}
pub const MACROS: [&str; 9] = [
    "ScriptNote",
    "Beats",
    "Cards",
    "Preview",
    "Assistant",
    "Find",
    "Focus",
    "Numbering",
    "History",
];
pub const LOCALES: [&str; 9] = [
    "en-US", "en-GB", "hi-IN", "ta-IN", "te-IN", "ml-IN", "kn-IN", "bn-IN", "en-IN",
];
pub const STEPS: [(&str, &str, &str, &str); 10] = [
    (
        "Script",
        "Write a scene heading",
        "Start with INT. or EXT., then add the location and time of day. The editor capitalizes the heading automatically.",
        "Add a heading",
    ),
    (
        "Script",
        "Move from action to dialogue",
        "Press Enter after a heading to write action. Tab on a new action line creates a character cue. Enter after a cue opens dialogue.",
        "Try Enter and Tab",
    ),
    (
        "Element",
        "Choose an element",
        "Use the Home menu or Ctrl+1 through Ctrl+6. Parentheticals describe how a character speaks and use their own margins.",
        "Add a parenthetical",
    ),
    (
        "Navigator",
        "Jump between scenes",
        "Choose a scene in the Navigator to move the cursor. Its other tabs list characters, notes and outline levels.",
        "Jump to the tower",
    ),
    (
        "Beats",
        "Map your beats",
        "Double-click a beat to change the text, color and page goal. Right-click to connect it to a second beat.",
        "Link two beats",
    ),
    (
        "Cards",
        "Move an entire scene",
        "Drag an index card to change the order of scenes. Notes and dialogue travel with their scene.",
        "Move the first card",
    ),
    (
        "ScriptNote",
        "Leave a ScriptNote",
        "Place the caret in a paragraph and press Ctrl+M. Notes appear beside the page and in the Navigator.",
        "Add a note",
    ),
    (
        "Revisions",
        "Mark a revision",
        "Choose a revision set and enable tracking. A mark appears next to the paragraphs you change.",
        "Mark a change",
    ),
    (
        "Collaborate",
        "Review together",
        "Open the same .flash file on a shared drive. Take the editing lock and save to publish edits. Reviewers can comment, reply and load changes.",
        "Show review steps",
    ),
    (
        "PDF",
        "Save and share",
        "Ctrl+S saves the editable .flash master. Use File to export a PDF, FDX, FDXT or Fountain copy. Preview shows page labels and title information.",
        "Show export options",
    ),
];
pub fn button(ui: &mut Ui, t: &str, w: f32) -> Response {
    ui.add_sized(
        [w, 36.],
        Button::new(
            RichText::new(t)
                .font(font("Semibold", 14.))
                .color(Color32::WHITE),
        )
        .fill(rgb([30, 92, 190]))
        .corner_radius(6),
    )
}
fn title(ui: &mut Ui, t: &str, size: f32) {
    ui.label(
        RichText::new(t)
            .font(font("Semibold", size))
            .color(ui.visuals().strong_text_color()),
    );
}
pub fn theme_row(ui: &mut Ui, p: &mut Preferences) {
    ui.horizontal(|ui| {
        for (n, v) in ["System", "Light", "Dark"].iter().enumerate() {
            ui.selectable_value(&mut p.theme, n, *v);
        }
    });
}
impl Studio {
    pub fn apply_prefs(&mut self, ctx: &Context) {
        let p = &self.store.prefs;
        self.dark = match p.theme {
            1 => false,
            2 => true,
            _ => ctx.system_theme() == Some(Theme::Dark),
        };
        self.nav = p.show_nav;
        self.zoom = p.zoom;
        self.panel.author = if p.review_name.trim().is_empty() {
            p.writer.clone()
        } else {
            p.review_name.clone()
        };
        ctx.set_zoom_factor(p.scale);
        self.visuals(ctx);
    }
    pub fn visuals(&self, ctx: &Context) {
        let mut v = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        let selected = [ACCENT, rgb([118, 77, 172]), rgb([4, 119, 107])][self.store.prefs.accent];
        v.selection.bg_fill = selected;
        v.selection.stroke = Stroke::new(1_f32, Color32::WHITE);
        if self.dark {
            v.widgets.noninteractive.fg_stroke.color = rgb([212, 219, 233]);
            v.widgets.inactive.fg_stroke.color = rgb([223, 229, 241]);
        }
        v.window_corner_radius = CornerRadius::same(10);
        v.window_fill = if self.dark {
            rgb([38, 42, 50])
        } else {
            Color32::WHITE
        };
        v.panel_fill = if self.dark {
            rgb([36, 39, 46])
        } else {
            rgb([248, 250, 253])
        };
        v.widgets.inactive.bg_fill = if self.dark {
            rgb([55, 62, 74])
        } else {
            rgb([231, 237, 245])
        };
        v.widgets.hovered.bg_fill = if self.dark {
            rgb([69, 86, 108])
        } else {
            rgb([211, 228, 248])
        };
        ctx.set_visuals(v);
        ctx.style_mut(|s| {
            s.spacing.button_padding = vec2(7., 4.);
            s.spacing.interact_size.y = 23.;
            s.spacing.menu_margin = Margin::same(10);
        });
    }
    pub fn welcome_done(&mut self, ctx: &Context, tour: bool) {
        self.store.prefs.onboarded = true;
        self.apply_prefs(ctx);
        self.persist();
        self.reset(self.store.prefs.blank(0), None);
        if tour {
            self.start_tour()
        }
    }
    pub fn start_screen(&mut self, ctx: &Context) {
        let area = ctx.screen_rect();
        let dark = self.dark;
        if self.start == Start::Splash {
            CentralPanel::default()
                .frame(Frame::NONE.fill(rgb([17, 33, 57])))
                .show(ctx, |ui| {
                    let p = ui.painter();
                    let c = area.center();
                    p.image(
                        self.badge.id(),
                        Rect::from_center_size(c - vec2(0., 32.), Vec2::splat(84.)),
                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                        Color32::WHITE,
                    );
                    p.text(
                        c + vec2(0., 43.),
                        Align2::CENTER_CENTER,
                        "Flash Draft",
                        font("Semibold", 32.),
                        Color32::WHITE,
                    );
                });
            ctx.request_repaint_after(Duration::from_millis(480));
            if self.first_frame.elapsed() > Duration::from_millis(450)
                || ctx.input(|i| i.pointer.any_click())
            {
                self.start = Start::Welcome;
                ctx.request_repaint()
            }
            return;
        }
        let mut action = None;
        let mut recent = None;
        let mut finish = None;
        CentralPanel::default().frame(Frame::NONE.fill(if dark { rgb([22, 25, 32]) } else { rgb([231, 237, 245]) })).show(ctx, |ui| {
            let w = area.width().min(970.) - 40.;
            let h = (area.height() - 36.).clamp(365., 540.);
            let r = Rect::from_center_size(area.center(), vec2(w, h));
            let bw = (w * 0.35).min(331.);
            let rail = Rect::from_min_size(r.min, vec2(bw, h));
            let paint = ui.painter();
            paint.rect_filled(r.translate(vec2(0., 5.)).expand(2.), 16, Color32::from_black_alpha(12));
            paint.rect_filled(r, 14, ui.visuals().window_fill);
            paint.rect_filled(rail, CornerRadius { nw: 14, sw: 14, ..Default::default() }, rgb([19, 36, 65]));
            let p = paint.with_clip_rect(rail.shrink(2.));
            let left = rail.min + vec2(27., 28.);
            p.image(self.badge.id(), Rect::from_min_size(left, Vec2::splat(37.)), Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)), Color32::WHITE);
            p.text(left + vec2(47., 18.), Align2::LEFT_CENTER, "Flash Draft", font("Semibold", 21.), Color32::WHITE);
            let intro = self.start == Start::Welcome;
            let sub = rgb([157, 194, 243]);
            p.text(
                left + vec2(0., 84.),
                Align2::LEFT_TOP,
                if intro { "Your first page" } else { "Your workspace" },
                font("Semibold", if bw < 255. { 21. } else { 26. }),
                Color32::WHITE,
            );
            p.text(left + vec2(0., 125.), Align2::LEFT_TOP, format!("Screenwriting   /   {VERSION}"), font("UI", 14.), sub);
            // Stacked sheets use the same margins and cue indentation as the editor.
            let y = rail.top() + (h * 0.51).max(205.);
            for n in 0..3 {
                let at = pos2(rail.left() + bw * 0.18 + n as f32 * 16., y + n as f32 * 16.);
                let sheet = Rect::from_min_size(at, vec2(bw * 0.71, 285.));
                p.rect_filled(sheet, 5, [rgb([52, 80, 125]), rgb([91, 137, 194]), rgb([240, 245, 255])][n]);
                if n == 2 {
                    p.rect_filled(Rect::from_min_size(at + vec2(18., -7.), vec2(13., 34.)), 2, rgb([217, 49, 68]));
                    for (j, (x, l)) in [(0., 0.60), (0., 0.96), (0., 0.8), (0.36, 0.25), (0.18, 0.65), (0.18, 0.52), (0., 0.87), (0., 0.7), (0.38, 0.21), (0.18, 0.54)].iter().enumerate() {
                        let point = at + vec2(20. + x * (sheet.width() - 40.), 47. + j as f32 * 15. + (j / 3) as f32 * 11.);
                        p.rect_filled(Rect::from_min_size(point, vec2(l * (sheet.width() - 40.), 5.)), 2, if j == 0 { rgb([49, 87, 142]) } else { rgb([174, 194, 221]) });
                    }
                }
            }
            let pad = if w < 760. { 20. } else { 43. };
            let content = Rect::from_min_max(rail.right_top() + vec2(pad, 26.), r.max - vec2(pad, 22.));
            ui.scope_builder(UiBuilder::new().max_rect(content), |ui| {
                ui.set_clip_rect(content);
                ScrollArea::vertical().id_salt("landing").show(ui, |ui| {
                    ui.set_width(content.width() - 10.);
                    ui.spacing_mut().item_spacing.y = 9.;
                    if intro {
                        ui.add_space(6.);
                        title(ui, "Welcome to Flash Draft", if w < 710. { 23. } else { 31. });
                        ui.label("Set up your writing space. You can change these choices later in Preferences.");
                        ui.add_space(10.);
                        ui.label(bold("Writer’s name"));
                        let field = ui.add_sized(
                            [ui.available_width(), 33.],
                            TextEdit::singleline(&mut self.store.prefs.writer).margin(Margin::symmetric(8, 6)).hint_text("Optional  •  used on new title pages"),
                        );
                        if !field.has_focus() {
                            ui.painter().rect_stroke(field.rect, 4, Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color), StrokeKind::Inside);
                        }
                        ui.add_space(5.);
                        ui.label(bold("Appearance"));
                        let prev = self.store.prefs.theme;
                        theme_row(ui, &mut self.store.prefs);
                        if prev != self.store.prefs.theme {
                            self.apply_prefs(ctx)
                        }
                        ui.add_space(9.);
                        Frame::group(ui.style()).inner_margin(14).show(ui, |ui| {
                            ui.set_width((ui.available_width() - 1.).max(160.));
                            ui.label(bold("Take a guided tour"));
                            ui.label("Explore 10 tools in a practice script. Finish on a blank page. No practice changes are saved.");
                        });
                        ui.add_space(9.);
                        ui.horizontal_wrapped(|ui| {
                            if button(ui, "Start tutorial   →", 155.).clicked() {
                                finish = Some(true)
                            }
                            if ui.add_sized([142., 36.], Button::new("Skip tutorial")).clicked() {
                                finish = Some(false)
                            }
                        });
                    } else {
                        let name = self.store.prefs.writer.split_whitespace().next().unwrap_or_default();
                        title(ui, &if name.is_empty() { "Start writing".to_string() } else { format!("Welcome back, {}", name.chars().take(20).collect::<String>()) }, 26.);
                        ui.horizontal_wrapped(|ui| {
                            if button(ui, "+   New screenplay", 167.).clicked() {
                                action = Some("New")
                            }
                            if ui.add_sized([137., 36.], Button::new("Open project…")).clicked() {
                                action = Some("Open")
                            }
                        });
                        ui.add_space(7.);
                        ui.label(bold("Templates"));
                        ui.horizontal_wrapped(|ui| {
                            for t in ["Screenplay", "Short Film", "Television"] {
                                if ui.add_sized([110., 31.], Button::new(t)).clicked() {
                                    action = Some(if t == "Screenplay" { "New" } else { t })
                                }
                            }
                        });
                        ui.add_space(8.);
                        ui.horizontal(|ui| {
                            ui.label(bold("Recent projects"));
                            ui.with_layout(eg::Layout::right_to_left(Align::Center), |ui| {
                                if !self.store.prefs.recent.is_empty() && ui.small_button("Clear list").clicked() {
                                    self.store.prefs.recent.clear();
                                    self.persist()
                                }
                            });
                        });
                        ui.separator();
                        ScrollArea::vertical().id_salt("recent").max_height(145.).auto_shrink([false, false]).show(ui, |ui| {
                            if self.store.prefs.recent.is_empty() {
                                ui.label("Open or save a project to see it here.");
                            }
                            for path in &self.store.prefs.recent {
                                ui.horizontal(|ui| {
                                    let t = path.file_name().unwrap_or_default().to_string_lossy();
                                    if ui
                                        .add_sized([(ui.available_width() - 112.).max(70.), 24.], Button::new(t.as_ref()).truncate().frame(false))
                                        .on_hover_text(path.display().to_string())
                                        .clicked()
                                    {
                                        recent = Some(path.clone())
                                    }
                                    ui.weak(storage::age(path));
                                });
                            }
                        });
                        ui.separator();
                        ui.horizontal(|ui| {
                            for cmd in ["Tutorial", "Preferences", "About"] {
                                if ui.button(cmd).clicked() {
                                    action = Some(cmd)
                                }
                            }
                        });
                    }
                    if !self.store.warning.is_empty() {
                        ui.colored_label(Color32::from_rgb(210, 108, 50), &self.store.warning);
                    }
                    if !self.notice.is_empty() {
                        ui.label(&self.notice);
                    }
                });
            });
        });
        if self.panel.name.is_empty() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) && self.start == Start::Welcome {
                finish = Some(false)
            }
            if let Some(t) = finish {
                self.welcome_done(ctx, t)
            }
            if let Some(p) = recent {
                self.open(p)
            }
            if let Some(cmd) = action {
                self.act(cmd)
            }
            if self.start == Start::Home
                && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::O))
            {
                self.act("Open")
            }
            if self.start == Start::Home
                && ctx.input(|i| i.modifiers.command && i.key_pressed(Key::N))
            {
                self.act("New")
            }
        }
    }
    pub fn start_tour(&mut self) {
        if self.tour.is_some() {
            return;
        }
        if self.dirty
            && !self.preview
            && let Err(e) = self.store.autosave(&self.doc)
        {
            self.store.warning = format!("Could not create a recovery copy • {e}");
        }
        self.tour = Some(Tour {
            step: 0,
            tried: false,
            doc: std::mem::take(&mut self.doc),
            cur: self.cur,
            anchor: self.anchor,
            tab: self.tab,
            view: self.view,
            nav: self.nav,
            nav_tab: self.nav_tab,
            split: self.split,
            focus: self.focus,
            origin: self.start,
            notice: std::mem::take(&mut self.notice),
            filter: std::mem::take(&mut self.filter),
            scroll: self.scroll,
        });
        self.start = Start::Writing;
        self.split = 0;
        self.focus = false;
        self.tour_step(0, false);
    }
    pub fn finish_tour(&mut self) {
        if let Some(t) = self.tour.take() {
            self.doc = t.doc;
            self.cur = t.cur;
            self.anchor = t.anchor;
            self.tab = t.tab;
            self.view = t.view;
            self.nav = t.nav;
            self.nav_tab = t.nav_tab;
            self.split = t.split;
            self.focus = t.focus;
            self.start = t.origin;
            self.notice = t.notice;
            self.filter = t.filter;
            self.scroll = t.scroll;
            self.layout = layout(&self.doc);
            self.smart.clear();
        }
    }
    pub fn tour_step(&mut self, n: usize, tried: bool) {
        let Some(t) = &mut self.tour else { return };
        t.step = n;
        t.tried = tried;
        self.tab = match n {
            7 => 8,
            9 => 1,
            _ => 0,
        };
        self.nav_tab = 0;
        self.nav = true;
        self.view = View::Script;
        self.doc = if n == 0 && !tried {
            Doc::default()
        } else {
            Doc::sample()
        };
        let d = &mut self.doc;
        let mut i = 0;
        match n {
            0 => d.paragraphs.truncate(1),
            1 => {
                d.paragraphs.truncate(if tried { 4 } else { 1 });
                i = d.paragraphs.len() - 1
            }
            2 => {
                if !tried {
                    d.paragraphs.remove(4);
                }
                i = 4
            }
            3 if tried => i = 13,
            4 => {
                self.view = View::Beats;
                if !tried {
                    d.beats[1].links.clear()
                }
            }
            5 => {
                self.view = View::Cards;
                if tried {
                    let l = layout(d);
                    d.reorder(&l.scenes, 0, 1);
                }
            }
            6 => {
                self.nav_tab = 2;
                if !tried {
                    d.paragraphs[1].note.clear()
                }
                i = 1
            }
            7 if tried => {
                d.tracking = true;
                d.show_colors = true;
                d.mark(1);
                i = 1
            }
            8 if tried => {
                self.notice =
                    "Save a project   →   Share the folder   →   Send a review message".into()
            }
            9 if tried => self.notice = "Select PDF for reading or FDX for exchange.".into(),
            _ => {}
        }
        self.pos((i, 0), false);
        self.layout = layout(&self.doc);
        self.scroll = true;
    }
    pub fn coach(&mut self, ctx: &Context) {
        let t = self.tour.as_ref().unwrap();
        let (n, tried) = (t.step, t.tried);
        let (_, heading, description, example) = STEPS[n];
        let mut go = None;
        let mut finish = false;
        TopBottomPanel::bottom("guide")
            .frame(Frame::NONE.fill(rgb([18, 38, 67])).inner_margin(14))
            .show(ctx, |ui| {
                ui.visuals_mut().override_text_color = Some(Color32::WHITE);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("PRACTICE    {:02} / 10", n + 1))
                            .color(rgb([157, 203, 255]))
                            .size(13.),
                    );
                    ui.separator();
                    ui.label(RichText::new(heading).font(font("Semibold", 19.)));
                });
                ui.label(description);
                ui.horizontal_wrapped(|ui| {
                    if button(ui, if tried { "Reset example" } else { example }, 192.).clicked() {
                        go = Some((n, !tried))
                    }
                    if tried && n == 8 {
                        ui.label("Share folder → Take editing lock → Publish");
                    }
                    if tried && n == 9 {
                        ui.label("PDF for reading, FDX for exchange");
                    }
                    ui.with_layout(eg::Layout::right_to_left(Align::Center), |ui| {
                        if button(ui, if n == 9 { "Finish" } else { "Next   →" }, 98.).clicked() {
                            if n == 9 {
                                finish = true
                            } else {
                                go = Some((n + 1, false))
                            }
                        }
                        if n > 0 && ui.add(Button::new("Previous").frame(false)).clicked() {
                            go = Some((n - 1, false))
                        }
                        if ui.add(Button::new("Skip tour").frame(false)).clicked() {
                            finish = true
                        }
                    });
                });
            });
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            finish = true
        }
        if finish {
            self.finish_tour()
        } else if let Some((n, b)) = go {
            self.tour_step(n, b)
        }
    }
    pub fn spotlight(&self, ctx: &Context) {
        let t = self.tour.as_ref().unwrap();
        let key = STEPS[t.step].0;
        let r = ctx.data(|d| d.get_temp::<Rect>(Id::new(("tour", key))));
        if let Some(r) = r {
            ctx.layer_painter(LayerId::new(Order::Foreground, "highlight".into()))
                .rect_stroke(
                    r.expand(1.),
                    4,
                    (2.5, Color32::from_rgb(242, 146, 38)),
                    StrokeKind::Inside,
                );
        }
    }
}
