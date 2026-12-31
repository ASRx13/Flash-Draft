use super::*;
use serde::{Deserialize, Serialize};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::UNIX_EPOCH;
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub onboarded: bool,
    pub writer: String,
    pub theme: usize,
    pub center: bool,
    pub scale: f32,
    pub zoom: f32,
    pub seconds: u64,
    pub keep: usize,
    pub backup: Option<PathBuf>,
    pub recent: Vec<PathBuf>,
    pub font: usize,
    pub paper: usize,
    pub smart: bool,
    pub continueds: bool,
    pub numbers: bool,
    pub dictionary: String,
    pub correct: bool,
    pub locale: String,
    pub review_name: String,
    pub notify: bool,
    pub shortcuts: Vec<usize>,
    pub remember: bool,
    pub accent: usize,
    pub show_nav: bool,
    pub margins: f32,
    pub spacing: f32,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            onboarded: false,
            writer: String::new(),
            theme: 0,
            center: true,
            scale: 1.,
            zoom: 1.,
            seconds: 5,
            keep: 15,
            backup: None,
            recent: vec![],
            font: 0,
            paper: 0,
            smart: true,
            continueds: true,
            numbers: false,
            dictionary: String::new(),
            correct: false,
            locale: "en-US".into(),
            review_name: String::new(),
            notify: true,
            shortcuts: vec![0, 1, 5, 3],
            remember: true,
            accent: 0,
            show_nav: true,
            margins: 1.5,
            spacing: 1.,
        }
    }
}
impl Preferences {
    pub fn normalize(&mut self) {
        self.theme = self.theme.min(2);
        self.accent = self.accent.min(2);
        self.scale = self.scale.clamp(0.85, 1.4);
        self.zoom = self.zoom.clamp(0.55, 1.65);
        self.seconds = self.seconds.clamp(1, 300);
        self.keep = self.keep.clamp(2, 100);
        self.recent.truncate(12);
        self.font = self.font.min(1);
        self.paper = self.paper.min(2);
        self.margins = self.margins.clamp(0.75, 2.);
        self.spacing = self.spacing.clamp(1., 1.5);
        self.shortcuts.resize(4, 0);
        for s in &mut self.shortcuts {
            *s = (*s).min(8)
        }
    }
    pub fn remember(&mut self, p: &Path) {
        if self.remember {
            let p = std::path::absolute(p).unwrap_or_else(|_| p.into());
            self.recent.retain(|v| *v != p);
            self.recent.insert(0, p);
            self.recent.truncate(12)
        }
    }
    pub fn blank(&self, kind: usize) -> Doc {
        let mut d = Doc {
            author: self.writer.trim().into(),
            automatic_continued: self.continueds,
            numbers: self.numbers,
            line_spacing: self.spacing,
            ..Default::default()
        };
        for k in [0, 1, 2, 7, 8] {
            d.elements[k].left = self.margins
        }
        if kind == 1 {
            d.title = "Untitled short".into();
            d.cover = true;
            for (j, n) in ["Setup", "Turn", "Resolution"].iter().enumerate() {
                d.beats.push(Beat {
                    title: n.to_string(),
                    x: 28. + j as f32 * 268.,
                    rgb: COLORS[j],
                    ..Default::default()
                })
            }
        }
        if kind == 2 {
            d.title = "Untitled episode".into();
            d.cover = true;
            d.paragraphs = vec![
                P::new(9, "TEASER"),
                P::new(1, ""),
                P::new(10, "END OF TEASER"),
                P::new(9, "ACT ONE"),
                P::new(1, ""),
                P::new(10, "END OF ACT ONE"),
            ];
        }
        d
    }
}
pub fn now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
pub fn age(path: &Path) -> String {
    let sec = path
        .metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|v| v.elapsed().ok())
        .map(|d| d.as_secs());
    match sec {
        None => "Unavailable".into(),
        Some(0..60) => "Just now".into(),
        Some(t) if t < 3600 => format!("{} min ago", t / 60),
        Some(t) if t < 86400 => format!("{} h ago", t / 3600),
        Some(t) => format!("{} days ago", t / 86400),
    }
}
fn lock(path: &Path) -> Option<fs::File> {
    let f = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)
        .ok()?;
    f.try_lock().ok()?;
    Some(f)
}
// Log only the most recent Rust panic location, never the payload or document.
pub fn install_panic_log() {
    let Some(base) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let root = PathBuf::from(base).join("FlashDraft/Logs");
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(loc) = info.location() {
            let module = loc.file().rsplit(['/', '\\']).next().unwrap_or("unknown");
            let log = format!(
                "Flash Draft {}\nTime (Unix ms) {}\nRust panic in {} at line {}\n",
                env!("CARGO_PKG_VERSION"),
                now(),
                module,
                loc.line()
            );
            let _ = fs::create_dir_all(&root);
            let _ = files::write(&root.join("last-panic.txt"), log.as_bytes());
        }
        default_hook(info);
    }));
}
pub struct Storage {
    pub base: PathBuf,
    pub recovery: PathBuf,
    pub session: Option<fs::File>,
    pub warning: String,
    pub prefs: Preferences,
    pub temp: Option<tempfile::TempDir>,
    pub id: String,
    pub versions: Vec<PathBuf>,
    pub version_index: usize,
    pub restored: Option<Doc>,
    pub baseline: Option<u64>,
}
pub fn fingerprint(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}
fn new_id() -> String {
    format!(
        "{:x}-{:x}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )
}
fn project_id(p: &Path) -> String {
    format!(
        "{:016x}",
        fingerprint(
            std::path::absolute(p)
                .unwrap_or_else(|_| p.into())
                .to_string_lossy()
                .to_lowercase()
                .as_bytes()
        )
    )
}
impl Storage {
    pub fn init(preview: bool) -> Self {
        let temp = preview.then(|| tempfile::tempdir().expect("test profile"));
        let base = temp
            .as_ref()
            .map(|t| t.path().to_owned())
            .unwrap_or_else(|| {
                std::env::var_os("LOCALAPPDATA")
                    .map(PathBuf::from)
                    .unwrap_or_else(std::env::temp_dir)
                    .join("FlashDraft")
            });
        let mut store = Self::at(base);
        store.temp = temp;
        store
    }
    pub fn at(base: PathBuf) -> Self {
        let mut warning = String::new();
        for dir in [
            "Settings",
            "Recovery",
            "Backups",
            "Autosave",
            "Cache",
            "Logs",
            "Templates",
            "Dictionaries",
        ] {
            if let Err(e) = fs::create_dir_all(base.join(dir)) {
                warning = format!("User data unavailable • {e}");
            }
        }
        let settings = base.join("Settings/preferences.json");
        let mut prefs: Preferences = match fs::read(&settings) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|_| {
                let _ = fs::rename(
                    &settings,
                    settings.with_extension(format!("invalid-{}", now())),
                );
                warning = "Unreadable preferences. Defaults restored.".into();
                Preferences::default()
            }),
            Err(_) => Default::default(),
        };
        prefs.normalize();
        let mut session = None;
        let mut recovery = base.join("Recovery/draft.flash");
        // Claim an abandoned recovery slot before a new one. Each window has its own lock.
        let mut slots: Vec<_> = (0..32)
            .map(|i| base.join(format!("Recovery/draft-{i}.flash")))
            .collect();
        slots.sort_by_key(|p| std::cmp::Reverse(modified(p)));
        for p in slots {
            if let Some(f) = lock(&p.with_extension("lock")) {
                session = Some(f);
                recovery = p;
                break;
            }
        }
        if session.is_none() {
            warning = "Recovery unavailable. Save manually.".into()
        }
        Self {
            base,
            recovery,
            session,
            warning,
            prefs,
            temp: None,
            id: new_id(),
            versions: vec![],
            version_index: 0,
            restored: None,
            baseline: None,
        }
    }
    pub fn persist(&self) -> Res<()> {
        files::write(
            &self.base.join("Settings/preferences.json"),
            &serde_json::to_vec_pretty(&self.prefs)?,
        )
    }
    pub fn recover(&mut self, legacy: Option<&Path>) -> Option<Doc> {
        self.session.as_ref()?;
        if !self.recovery.exists()
            && let Some(p) = legacy
            && p.is_file()
            && !self.base.join("Settings/legacy-imported").exists()
            && let Ok(d) = files::load(p)
            && self.autosave(&d).is_ok()
        {
            let _ = files::write(&self.base.join("Settings/legacy-imported"), b"1");
        }
        if !self.recovery.exists() {
            return None;
        }
        match files::load(&self.recovery) {
            Ok(d) => Some(d),
            Err(e) => {
                let preserve = self.recovery.with_extension(format!("invalid-{}", now()));
                if fs::rename(&self.recovery, &preserve).is_err() {
                    self.session = None
                }
                self.warning = format!("Damaged recovery kept in Recovery • {e}");
                let previous = self.base.join("Autosave").join(self.recovery.file_name()?);
                let d = files::load(&previous).ok()?;
                self.warning =
                    "Restored the prior autosave. Damaged recovery preserved. Save a copy.".into();
                if self.session.is_some() {
                    let _ = self.autosave(&d);
                }
                Some(d)
            }
        }
    }
    pub fn autosave(&self, d: &Doc) -> Res<()> {
        if self.session.is_none() {
            return Err("Recovery slot unavailable".into());
        }
        let data = files::native_bytes(d)?;
        // Keep the previous complete autosave until its successor is durable.
        if self.recovery.exists() {
            let previous = self
                .base
                .join("Autosave")
                .join(self.recovery.file_name().unwrap());
            files::write(&previous, &fs::read(&self.recovery)?)?;
        }
        files::write(&self.recovery, &data)
    }
    pub fn clear(&mut self) {
        if self.session.is_some() {
            for p in [
                self.recovery.clone(),
                self.base
                    .join("Autosave")
                    .join(self.recovery.file_name().unwrap()),
            ] {
                if p.exists()
                    && let Err(e) = fs::remove_file(p)
                {
                    self.warning = format!("Old recovery retained • {e}");
                }
            }
        }
    }
    pub fn identify(&mut self, path: Option<&Path>) {
        self.id = path.map(project_id).unwrap_or_else(new_id);
        self.baseline = path.and_then(|p| fs::read(p).ok()).map(|b| fingerprint(&b));
        self.restored = None;
        self.versions.clear();
    }
    pub fn root(&self) -> PathBuf {
        self.prefs
            .backup
            .clone()
            .unwrap_or_else(|| self.base.join("Backups"))
            .join(&self.id)
    }
    fn list(&self) -> Vec<PathBuf> {
        Self::snapshots(self.root())
    }
    fn snapshots(root: PathBuf) -> Vec<PathBuf> {
        let mut v: Vec<_> = fs::read_dir(root)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.starts_with("snapshot-") && s.ends_with(".flash"))
            })
            .collect();
        v.sort_by(|a, b| b.cmp(a));
        v
    }
    pub fn latest_good(&self, path: &Path) -> Option<Doc> {
        Self::snapshots(self.root().with_file_name(project_id(path)))
            .iter()
            .find_map(|p| files::load(p).ok())
    }
    pub fn snapshot(&self, bytes: &[u8], tag: &str) -> Res<()> {
        let root = self.root();
        fs::create_dir_all(&root)?;
        let mut v = self.list();
        if let Some(p) = v.first()
            && fs::read(p).is_ok_and(|b| b == bytes)
        {
            return Ok(());
        }
        let p = root.join(format!("snapshot-{}-{}-{tag}.flash", now(), new_id()));
        files::write(&p, bytes)?;
        for old in v.drain(..).skip(self.prefs.keep - 1) {
            fs::remove_file(old)?;
        }
        Ok(())
    }
    pub fn versions(&mut self) {
        self.versions = self.list();
        self.select(0);
    }
    pub fn select(&mut self, i: usize) {
        self.version_index = i;
        self.restored = self.versions.get(i).and_then(|p| files::load(p).ok());
    }
    pub fn save(&mut self, path: &Path, current: bool, d: &Doc) -> Res<()> {
        let data = files::native_bytes(d)?;
        let oldid = self.id.clone();
        let oldhash = self.baseline;
        let dest_id = project_id(path);
        let unsaved = oldid.contains('-').then(|| self.root());
        let same = current || dest_id == self.id;
        self.id = dest_id;
        let result = (|| -> Res<()> {
            let _guard = lock(&self.base.join(format!("Recovery/write-{}.lock", self.id)))
                .ok_or("Another writer is saving. Please try again.")?;
            if path.try_exists()? {
                let old = fs::read(path)?;
                if same && Some(fingerprint(&old)) != oldhash {
                    return Err("Project changed on disk. Use Save As.".into());
                }
                self.snapshot(&old, "previous")?;
            } else if same && oldhash.is_some() {
                return Err("Project moved or deleted. Use Save As.".into());
            }
            files::write(path, &data)
        })();
        if let Err(e) = result {
            self.id = oldid;
            return Err(e);
        }
        self.baseline = Some(fingerprint(&data));
        if let Some(old) = unsaved
            && old.is_dir()
            && !self.root().exists()
            && let Err(e) = fs::rename(old, self.root())
        {
            self.warning =
                format!("Previous snapshots remain under the original draft folder • {e}");
        }
        if let Err(e) = self.snapshot(&data, "saved") {
            self.warning = format!("Saved, but backup failed • {e}")
        }
        Ok(())
    }
}
impl Studio {
    pub fn persist(&mut self) {
        if let Err(e) = self.store.persist() {
            self.store.warning = format!("Cannot save preferences • {e}")
        }
    }
    pub fn remember(&mut self, p: &Path) {
        self.store.prefs.remember(p);
        self.persist()
    }
    pub fn checkpoint(&mut self, tag: &str) -> bool {
        match files::native_bytes(&self.doc).and_then(|b| self.store.snapshot(&b, tag)) {
            Ok(()) => true,
            Err(e) => {
                self.notice = format!("Backup failed • {e}");
                false
            }
        }
    }
    pub fn restore(&mut self, scene: Option<usize>) {
        let Some(d) = self.store.restored.clone() else {
            return;
        };
        if !self.checkpoint("before-restore") {
            return;
        }
        self.record(false);
        if let Some(start) = scene {
            let end = d
                .paragraphs
                .iter()
                .enumerate()
                .skip(start + 1)
                .find(|(_, p)| p.k() == 1)
                .map_or(d.paragraphs.len(), |(i, _)| i);
            let i = self.doc.paragraphs.len();
            self.doc
                .paragraphs
                .extend_from_slice(&d.paragraphs[start..end]);
            for p in &mut self.doc.paragraphs[i..] {
                p.anchors.clear()
            }
            self.jump(i);
        } else {
            self.doc = d;
            self.jump(0)
        }
        self.changed();
        self.panel("");
        self.notice = "Restored into the editor. Save to keep changes.".into();
    }
}
