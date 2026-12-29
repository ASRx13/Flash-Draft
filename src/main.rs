#![cfg_attr(not(test), windows_subsystem = "windows")]
mod editor;
mod files;
mod model;
mod panels;
mod print;
mod spell;
#[cfg(test)]
mod tests;
mod ui;
mod views;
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
    thread: String,
    check: usize,
    enabled: [bool; 7],
    beat: usize,
    minutes: u32,
    compare: String,
    edit_idx: usize,
}
type Snapshot = (Doc, Pos, Pos);
struct Studio {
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
    recovery: PathBuf,
    voice: Option<std::process::Child>,
    session: Option<fs::File>,
    last_read: Instant,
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
        let dir = std::env::current_exe().unwrap().with_file_name(if preview {
            ".preview"
        } else {
            ".flash-data"
        });
        let _ = fs::create_dir_all(&dir);
        let session = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("session.lock"))
            .ok()
            .filter(|f| f.try_lock().is_ok());
        let recovery = dir.join("recovery.flash");
        let mut app = Self {
            spell: Default::default(),
            doc: Doc::sample(),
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
            nav: true,
            nav_tab: 0,
            filter: String::new(),
            dark: false,
            focus: false,
            zoom: 1.,
            board_zoom: 0.85,
            scroll: false,
            smart: vec![],
            pick: 0,
            notice: "Sample script    •    Ctrl+N for a blank screenplay".into(),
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
            recovery,
            voice: None,
            session,
            last_read: Instant::now(),
        };
        if app.session.is_some() && app.recovery.exists() && !preview {
            match files::load(&app.recovery) {
                Ok(d) => {
                    app.doc = d;
                    app.dirty = true;
                    app.notice = "Recovered unsaved work. Use Save As to keep it.".into()
                }
                Err(e) => {
                    app.notice = format!("Recovery retained • {e}");
                    app.session = None
                }
            }
        } else if !preview && let Some(path) = args {
            app.open(PathBuf::from(path))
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
        self.dirty = true;
        self.saved = Some(Instant::now());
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
        self.clear_recovery();
        self.doc = d;
        self.path = path;
        self.stamp = self.path.as_ref().and_then(modified);
        self.undo.clear();
        self.redo.clear();
        self.layout = layout(&self.doc);
        self.link = None;
        self.panel.thread.clear();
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
                self.reset(d, native.then_some(p));
                if !native {
                    self.changed();
                    self.notice =
                        "Imported copy   •   Check formatting, then save as .flash".into();
                }
            }
            Err(e) => self.notice = format!("Open failed • {e}"),
        }
    }
    fn clear_recovery(&mut self) {
        self.saved = None;
        if self.session.is_some() && !self.preview {
            let _ = fs::remove_file(&self.recovery);
        }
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
            "New" => self.reset(Doc::default(), None),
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
        let r = (|| -> Res<()> {
            let bytes = match fmt {
                "flash" => serde_json::to_vec_pretty(&self.doc)?,
                "fdx" => files::xml(&self.doc).into_bytes(),
                "txt" => self.report_text().into_bytes(),
                _ => files::fountain(&self.doc).into_bytes(),
            };
            files::write(&p, &bytes)
        })();
        match r {
            Err(e) => {
                self.notice = e.to_string();
                false
            }
            Ok(()) => {
                self.notice = format!("Saved {}", p.display());
                if fmt == "flash" {
                    self.stamp = modified(&p);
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
        if self.panel.name.is_empty()
            && let Some(path) =
                ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
        {
            self.incoming = Some(path);
            self.request("Open")
        }
        if self
            .saved
            .is_some_and(|t| t.elapsed() > Duration::from_millis(950))
            && self.session.is_some()
            && !self.preview
        {
            self.saved = None;
            let res = serde_json::to_vec(&self.doc)
                .map_err(|e| e.to_string())
                .and_then(|b| files::write(&self.recovery, &b).map_err(|e| e.to_string()));
            if let Err(e) = res {
                self.notice = format!("Recovery failed • {e}")
            }
        }
        let script_input = self.panel.name.is_empty()
            && !self.context
            && !ctx.wants_keyboard_input()
            && self.view == View::Script;
        if self.panel.name.is_empty() && !self.context && !ctx.wants_keyboard_input() {
            self.keys(ctx);
        }
        self.context = false;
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
            .show(ctx, |ui| match self.view {
                View::Script => self.script(ui),
                View::Beats => self.board(ui),
                View::Cards | View::Scenes => self.cards(ui),
                View::Reports => self.reports(ui),
            });
        self.dialog(ctx);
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
