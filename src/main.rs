#![cfg_attr(not(test), windows_subsystem = "windows")]
mod editor;
mod export;
mod files;
mod model;
mod panels;
mod preferences;
mod print;
mod review;
mod shaping;
mod spell;
mod storage;
#[cfg(test)]
mod tests;
mod ui;
mod views;
mod welcome;
use eframe::egui::{self as eg, *};
use files::Res;
use model::Layout;
use model::*;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};
const BADGE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/window.rgba"));
const ACCENT: Color32 = Color32::from_rgb(25, 104, 181);
const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION_MAJOR"),
    ".",
    env!("CARGO_PKG_VERSION_MINOR")
);
fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}
fn fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    for (name, file) in [
        ("Icon", "segmdl2.ttf"),
        ("UI", "segoeui.ttf"),
        ("Semibold", "segoeuib.ttf"),
        ("Page", "cour.ttf"),
        ("Mono", "consola.ttf"),
        ("Bold", "courbd.ttf"),
        ("Italic", "couri.ttf"),
        ("BoldItalic", "courbi.ttf"),
        ("Other", "Nirmala.ttc"),
    ] {
        let mut family = fonts.families[&FontFamily::Proportional].clone();
        if let Ok(bytes) = fs::read(
            Path::new(&std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into()))
                .join("Fonts")
                .join(file),
        ) {
            fonts
                .font_data
                .insert(name.into(), FontData::from_owned(bytes).into());
            family.insert(0, name.into());
        }
        if name == "UI" {
            fonts
                .families
                .insert(FontFamily::Proportional, family.clone());
        }
        fonts.families.insert(FontFamily::Name(name.into()), family);
    }
    if fonts.font_data.contains_key("Other") {
        for f in fonts.families.values_mut() {
            f.push("Other".into())
        }
    }
    ctx.set_fonts(fonts);
}
fn font(name: &'static str, n: f32) -> FontId {
    FontId::new(n, FontFamily::Name(name.into()))
}
fn bold(t: impl ToString) -> RichText {
    RichText::new(t.to_string()).font(font("Semibold", 14.))
}
fn main() -> eframe::Result {
    if std::env::args_os().nth(1).as_deref() != Some(std::ffi::OsStr::new("--self-test")) {
        storage::install_panic_log();
    }
    let icon = IconData {
        width: 128,
        height: 128,
        rgba: BADGE.to_vec(),
    };
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([1350., 870.])
            .with_min_inner_size([860., 580.])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Flash Draft",
        opts,
        Box::new(|cc| Ok(Box::new(Studio::new(&cc.egui_ctx)))),
    )
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum View {
    #[default]
    Script,
    Scenes,
    Cards,
    Beats,
    Reports,
}
#[derive(Default)]
struct Panel {
    element: usize,
    name: String,
    find: String,
    replace: String,
    author: String,
    msg: String,
    check: usize,
    enabled: [bool; 7],
    beat: usize,
    minutes: u32,
    compare: String,
    edit_idx: usize,
}
type Snapshot = (Doc, Pos, Pos);
struct Studio {
    review: review::Review,
    preview_cache: Option<Vec<print::Page>>,
    store: storage::Storage,
    start: welcome::Start,
    tour: Option<welcome::Tour>,
    category: usize,
    first_frame: Instant,
    preview_page: usize,
    draft_settings: storage::Preferences,
    proof: bool,
    spell: spell::Check,
    doc: Doc,
    layout: Layout,
    path: Option<PathBuf>,
    stamp: Option<SystemTime>,
    dirty: bool,
    saved: Option<Instant>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    typing: Option<Instant>,
    cur: Pos,
    anchor: Pos,
    tab: usize,
    view: View,
    panel: Panel,
    nav: bool,
    nav_tab: usize,
    filter: String,
    dark: bool,
    focus: bool,
    zoom: f32,
    board_zoom: f32,
    scroll: bool,
    smart: Vec<String>,
    pick: usize,
    notice: String,
    link: Option<usize>,
    drag: Option<usize>,
    report: usize,
    role: String,
    timer: Option<Instant>,
    badge: TextureHandle,
    pending: String,
    incoming: Option<PathBuf>,
    preview: bool,
    frame: usize,
    split: usize,
    swap: bool,
    preedit: String,
    context: bool,
    voice: Option<std::process::Child>,
}
impl Studio {
    fn new(ctx: &Context) -> Self {
        fonts(ctx);
        let mut style = Style::default();
        style.visuals = Visuals::light();
        style.spacing.item_spacing = vec2(6., 5.);
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
        ctx.set_style(style);
        let args = std::env::args_os().nth(1);
        let preview = cfg!(test) || args.as_deref() == Some(std::ffi::OsStr::new("--self-test"));
        if preview {
            ctx.style_mut(|s| s.animation_time = 0.001);
        }
        let store = storage::Storage::init(preview);
        let prefs = store.prefs.clone();
        let mut app = Self {
            start: welcome::Start::Writing,
            tour: None,
            category: 0,
            preview_page: 0,
            first_frame: Instant::now(),
            draft_settings: prefs.clone(),
            proof: false,
            store,
            spell: Default::default(),
            doc: prefs.blank(0),
            layout: Layout::default(),
            path: None,
            stamp: None,
            dirty: false,
            saved: None,
            undo: vec![],
            redo: vec![],
            typing: None,
            cur: (0, 0),
            anchor: (0, 0),
            tab: 0,
            view: View::Script,
            panel: Panel {
                enabled: [true; 7],
                minutes: 25,
                ..Default::default()
            },
            nav: prefs.show_nav,
            nav_tab: 0,
            filter: String::new(),
            dark: false,
            focus: false,
            zoom: prefs.zoom,
            board_zoom: 0.85,
            scroll: false,
            smart: vec![],
            pick: 0,
            notice: String::new(),
            link: None,
            drag: None,
            report: 0,
            role: String::new(),
            timer: None,
            badge: ctx.load_texture(
                "Flash Draft",
                ColorImage::from_rgba_unmultiplied([128, 128], BADGE),
                Default::default(),
            ),
            pending: String::new(),
            incoming: None,
            preview,
            frame: 0,
            split: 0,
            swap: false,
            preedit: String::new(),
            context: false,
            voice: None,
            review: Default::default(),
            preview_cache: None,
        };
        app.apply_prefs(ctx);
        if !preview {
            let legacy = std::env::current_exe()
                .ok()
                .map(|p| p.with_file_name(".flash-data").join("recovery.flash"));
            if let Some(d) = app.store.recover(legacy.as_deref()) {
                app.doc = d;
                app.dirty = true;
                app.notice = "Recovered unsaved work. Save a copy before continuing.".into();
            } else if let Some(path) = args {
                app.open(PathBuf::from(path))
            } else if !prefs.onboarded {
                app.start = welcome::Start::Splash;
            } else if prefs.center {
                app.start = welcome::Start::Home;
            }
        } else if !cfg!(test) {
            app.start = welcome::Start::Welcome;
        }
        app.layout = layout(&app.doc);
        app
    }
    fn p(&self) -> &P {
        &self.doc.paragraphs[self.cur.0]
    }
    fn range(&self) -> (Pos, Pos) {
        (self.anchor.min(self.cur), self.anchor.max(self.cur))
    }
    fn pos(&mut self, c: Pos, extend: bool) {
        self.cur = c;
        if !extend {
            self.anchor = c
        }
        self.smart.clear();
        self.typing = None;
    }
    fn jump(&mut self, i: usize) {
        self.pos((i.min(self.doc.paragraphs.len() - 1), 0), false);
        self.scroll = true;
        self.view = View::Script;
    }
    fn snapshot(&self) -> Snapshot {
        (self.doc.clone(), self.cur, self.anchor)
    }
    fn record(&mut self, typing: bool) {
        if !typing
            || self
                .typing
                .is_none_or(|t| t.elapsed() > Duration::from_millis(650))
        {
            self.undo.push(self.snapshot());
            if self.undo.len()
                > if self.doc.paragraphs.len() > 1000 {
                    20
                } else {
                    80
                }
            {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.typing = typing.then(Instant::now);
    }
    fn changed(&mut self) {
        self.preview_cache = None;
        for p in &mut self.doc.paragraphs {
            if !p.anchors.is_empty() || !p.runs.is_empty() {
                let n = p.len();
                p.anchors.retain(|r| r.0 <= n);
                p.runs.retain(|r| r.0 <= n);
            }
        }
        for pos in [&mut self.cur, &mut self.anchor] {
            pos.0 = pos.0.min(self.doc.paragraphs.len() - 1);
            pos.1 = pos.1.min(self.doc.paragraphs[pos.0].len());
        }
        self.dirty = true;
        self.saved.get_or_insert_with(Instant::now);
        self.layout = layout(&self.doc);
        self.notice.clear();
    }
    fn history(&mut self, back: bool) {
        let old = if back {
            self.undo.pop()
        } else {
            self.redo.pop()
        };
        if let Some((doc, c, a)) = old {
            let now = self.snapshot();
            if back {
                self.redo.push(now)
            } else {
                self.undo.push(now)
            }
            self.doc = doc;
            self.cur = c;
            self.anchor = a;
            self.link = None;
            self.smart.clear();
            self.typing = None;
            self.scroll = true;
            self.changed();
        }
    }
    fn panel(&mut self, name: &str) {
        self.smart.clear();
        self.panel.name = name.into();
        self.panel.edit_idx = self.cur.0;
        self.panel.check = 0;
        self.typing = None;
    }
    fn reset(&mut self, d: Doc, path: Option<PathBuf>) {
        self.stop();
        self.clear_recovery();
        self.start = welcome::Start::Writing;
        self.proof = false;
        self.tab = 0;
        self.split = 0;
        self.nav_tab = 0;
        self.focus = false;
        self.preedit.clear();
        self.store.identify(path.as_deref());
        self.preview_page = 0;
        self.doc = d;
        self.path = path;
        self.stamp = self.path.as_ref().and_then(modified);
        self.undo.clear();
        self.redo.clear();
        self.layout = layout(&self.doc);
        self.link = None;
        self.review = Default::default();
        self.preview_cache = None;
        self.panel.msg.clear();
        self.filter.clear();
        self.panel.find.clear();
        self.panel.replace.clear();
        self.drag = None;
        self.notice.clear();
        self.dirty = false;
        self.panel("");
        self.jump(0);
    }
    fn open(&mut self, p: PathBuf) {
        match files::load(&p) {
            Ok(d) => {
                let native = files::ext(&p) == "flash";
                self.reset(d, native.then_some(p.clone()));
                self.remember(&p);
                if !native {
                    self.changed();
                    self.notice =
                        "Imported copy   •   Check formatting, then save as .flash".into();
                }
            }
            Err(e) => {
                self.notice = format!("Open failed • {e}");
                if files::ext(&p) == "flash"
                    && let Some(copy) = self.store.latest_good(&p)
                {
                    self.store.restored = Some(copy);
                    self.panel("Recover backup?")
                }
            }
        }
    }
    fn clear_recovery(&mut self) {
        self.saved = None;
        self.store.clear();
    }
    fn request(&mut self, cmd: &str) {
        if self.dirty {
            self.pending = cmd.into();
            self.panel("Save changes?")
        } else {
            self.proceed(cmd)
        }
    }
    fn proceed(&mut self, cmd: &str) {
        match cmd {
            "New" | "Short Film" | "Television" => {
                let k = match cmd {
                    "Short Film" => 1,
                    "Television" => 2,
                    _ => 0,
                };
                self.reset(self.store.prefs.blank(k), None);
                if k == 2 {
                    self.jump(1)
                }
            }
            "Start Center" => {
                self.reset(self.store.prefs.blank(0), None);
                self.start = welcome::Start::Home;
            }
            "Example" => self.reset(Doc::sample(), None),
            "Open" => {
                if let Some(path) = self.incoming.take().or_else(pick_file) {
                    self.open(path)
                }
            }
            "Quit" => {
                self.clear_recovery();
                self.dirty = false;
                self.pending = "exit".into()
            }
            _ => {}
        }
    }
    fn save(&mut self, fmt: &str, as_new: bool) -> bool {
        #[cfg(test)]
        if as_new || self.path.is_none() {
            self.notice = format!("dialog.{fmt}");
            return false;
        }
        let requested = if !as_new && fmt == "flash" {
            self.path.clone()
        } else {
            None
        };
        let name: String = self
            .doc
            .title
            .chars()
            .filter(|c| !r#"\/:*?"<>|"#.contains(*c) && !c.is_control())
            .take(80)
            .collect();
        let Some(p) = requested.or_else(|| {
            rfd::FileDialog::new()
                .set_title(if fmt == "flash" {
                    "Save project"
                } else {
                    "Export copy"
                })
                .add_filter(fmt, &[fmt])
                .set_file_name(format!("{name}.{fmt}"))
                .save_file()
        }) else {
            return false;
        };
        if files::ext(&p) != fmt {
            self.notice = format!("Choose a .{fmt} filename");
            return false;
        }
        if self.path.as_ref() == Some(&p) && self.stamp != modified(&p) {
            self.notice = "A different version was saved on disk. Use Save As.".into();
            return false;
        }
        let r = if fmt == "flash" {
            self.save_project(&p)
        } else {
            self.export_bytes(fmt)
                .and_then(|bytes| files::write(&p, &bytes))
        };
        match r {
            Err(e) => {
                self.notice = e.to_string();
                false
            }
            Ok(()) => {
                self.notice = format!("Saved {}", p.display());
                if fmt == "flash" {
                    if self.path.as_ref() != Some(&p) {
                        self.review = Default::default();
                        self.review.active = self.panel.name == "Collaborate";
                        self.panel.msg.clear();
                    }
                    self.stamp = modified(&p);
                    self.remember(&p);
                    self.path = Some(p);
                    self.dirty = false;
                    self.clear_recovery()
                }
                true
            }
        }
    }
}
fn modified(p: &PathBuf) -> Option<SystemTime> {
    p.metadata().ok()?.modified().ok()
}
fn pick_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            "Screenplays",
            &["flash", "fdx", "fdxt", "pdf", "txt", "fountain"],
        )
        .pick_file()
}
impl eframe::App for Studio {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx);
    }
}
impl Studio {
    fn draw(&mut self, ctx: &Context) {
        if ctx.input(|i| i.viewport().close_requested()) && self.tour.is_some() {
            self.finish_tour();
        }
        if ctx.input(|i| i.viewport().close_requested()) && self.dirty {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.request("Quit");
        }
        if self.pending == "exit" {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        ctx.send_viewport_cmd(ViewportCommand::Title(format!(
            "{}{}   —   Flash Draft",
            self.doc.title,
            if self.dirty { " *" } else { "" }
        )));
        if self.tour.is_none()
            && self.panel.name.is_empty()
            && let Some(path) =
                ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
        {
            self.incoming = Some(path);
            self.request("Open")
        }
        if self
            .saved
            .is_some_and(|t| t.elapsed() >= Duration::from_secs(self.store.prefs.seconds))
            && self.store.session.is_some()
            && !self.preview
            && self.tour.is_none()
        {
            match self.store.autosave(&self.doc) {
                Ok(()) => self.saved = None,
                Err(e) => {
                    self.saved = Some(Instant::now());
                    self.store.warning = format!("Recovery failed • {e}")
                }
            }
        }
        if self.tour.is_none() {
            self.poll_review();
        }
        if self.dark != ctx.style().visuals.dark_mode {
            self.visuals(ctx)
        }
        if self.start != welcome::Start::Writing {
            self.start_screen(ctx);
            self.dialog(ctx);
            if self.preview && !cfg!(test) {
                self.test_view(ctx)
            }
            return;
        }
        if self.proof {
            self.print_preview(ctx);
            self.dialog(ctx);
            if self.preview && !cfg!(test) {
                self.test_view(ctx)
            }
            return;
        }
        let script_input = self.panel.name.is_empty()
            && !self.context
            && !ctx.wants_keyboard_input()
            && self.view == View::Script;
        if self.tour.is_none()
            && self.panel.name.is_empty()
            && !self.context
            && !ctx.wants_keyboard_input()
        {
            self.keys(ctx);
        }
        self.context = false;
        if self.tour.is_some() {
            self.coach(ctx);
        }
        if !self.focus {
            self.ribbon(ctx);
        }
        self.status(ctx);
        if self.nav && !self.focus && self.view == View::Script {
            self.navigator(ctx);
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(if self.dark {
                rgb([31, 33, 38])
            } else {
                rgb([194, 198, 204])
            }))
            .show(ctx, |ui| {
                if self.tour.is_some() {
                    ui.disable()
                }
                match self.view {
                    View::Script => self.script(ui),
                    View::Beats => self.board(ui),
                    View::Cards | View::Scenes => self.cards(ui),
                    View::Reports => self.reports(ui),
                }
            });
        self.dialog(ctx);
        if self.tour.is_some() {
            self.spotlight(ctx);
        }
        if script_input && ctx.input(|i| i.key_pressed(Key::Tab)) {
            ctx.memory_mut(|m| m.stop_text_input());
        }
        ctx.request_repaint_after(Duration::from_millis(400));
        if self.preview && !cfg!(test) {
            self.test_view(ctx)
        }
    }
}

#[cfg(test)]
mod interface_tests;
#[cfg(test)]
mod release_tests;
