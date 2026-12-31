use super::*;
#[cfg(test)]
mod tests;
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, Write};
use std::os::windows::fs::OpenOptionsExt;

const MAX_LOG: u64 = 4_000_000;

#[derive(Default, Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Message {
    id: String,
    author: String,
    pub body: String,
    page: usize,
    label: String,
    line: Option<usize>,
    quote: String,
    parent: String,
    at: u64,
    resolution: Option<bool>,
    #[serde(skip)]
    resolved: bool,
}
#[derive(Default)]
pub struct Review {
    pub active: bool,
    pub writer: Option<fs::File>,
    pub messages: Vec<Message>,
    pub last: Option<Instant>,
    pub unread: bool,
    pub updated: bool,
    reply: String,
    open_only: bool,
    problem: String,
    skipped: usize,
    seen: Option<(SystemTime, u64)>,
}

// A sidecar stays stable across atomic replacements of the project. Windows
// releases the writer's file lock even if the app is terminated.
fn claim(path: &Path) -> Res<fs::File> {
    let p = path.with_extension("flash.writer.lock");
    if p.is_symlink() {
        return Err("Invalid writing lock.".into());
    }
    let f = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .attributes(2)
        .open(p)?;
    f.try_lock()
        .map_err(|_| "Writing is locked. Ask the writer to release it or save a separate copy.")?;
    Ok(f)
}
fn signature(p: &Path) -> Option<(SystemTime, u64)> {
    let meta = fs::metadata(p).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}
fn parse(s: &str) -> (Vec<Message>, usize) {
    let mut rows = Vec::<Message>::new();
    let mut ids = std::collections::HashMap::<String, usize>::new();
    let mut skipped = 0;
    for (i, line) in s.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Ok(mut m) = serde_json::from_str::<Message>(line) else {
            skipped += 1;
            continue;
        };
        if let Some(done) = m.resolution {
            if let Some(&idx) = ids.get(&m.parent) {
                rows[idx].resolved = done;
            } else {
                skipped += 1
            }
            continue;
        }
        if m.id.is_empty() {
            m.id = format!("legacy-{i}")
        }
        if m.body.is_empty() || ids.contains_key(&m.id) {
            skipped += 1;
            continue;
        }
        if m.label.is_empty() {
            m.label = m.page.to_string()
        }
        if !m.parent.is_empty() && !ids.contains_key(&m.parent) {
            m.parent.clear();
        }
        ids.insert(m.id.clone(), rows.len());
        rows.push(m);
    }
    (rows, skipped)
}
impl Studio {
    pub fn save_project(&mut self, path: &Path) -> Res<()> {
        let current = self.path.as_deref() == Some(path);
        let _guard = if current && self.review.writer.is_some() {
            None
        } else {
            Some(claim(path)?)
        };
        self.store.save(path, current, &self.doc)?;
        if current {
            self.review.updated = false;
        }
        Ok(())
    }
    fn claim_writing(&mut self) -> Res<()> {
        let path = self.path.as_ref().ok_or("Save the project first.")?;
        let guard = claim(path)?;
        if modified(path) != self.stamp
            || Some(storage::fingerprint(&fs::read(path)?)) != self.store.baseline
        {
            self.review.updated = true;
            return Err("Load the latest draft before taking over.".into());
        }
        self.review.writer = Some(guard);
        self.review.active = true;
        self.notice = "You have the editing lock. Save to publish.".into();
        Ok(())
    }
    fn reload_shared(&mut self) -> Res<()> {
        if self.dirty {
            return Err("You have unsaved edits. Save a separate copy before reloading.".into());
        }
        let p = self.path.clone().ok_or("No shared draft.")?;
        let stamp = modified(&p);
        let doc = files::load(&p)?;
        if stamp != modified(&p) {
            return Err("Draft changed during reload. Try again.".into());
        }
        let pos = self.cur.0;
        let session = std::mem::take(&mut self.review);
        let msg = std::mem::take(&mut self.panel.msg);
        self.reset(doc, Some(p));
        self.review = session;
        self.review.updated = false;
        self.panel.msg = msg;
        self.jump(pos);
        self.notice = "Latest saved draft loaded.".into();
        Ok(())
    }
    pub fn poll_review(&mut self) {
        if !self.review.active
            || self
                .review
                .last
                .is_some_and(|t| t.elapsed() < Duration::from_secs(2))
        {
            return;
        }
        self.review.last = Some(Instant::now());
        let Some(p) = &self.path else { return };
        self.review.updated = self.stamp != modified(p);
        let sig = signature(&p.with_extension("flash.review.jsonl"));
        if (sig != self.review.seen
            || self.panel.name == "Collaborate" && !self.review.problem.is_empty())
            && let Err(e) = self.discussion(false)
        {
            self.review.problem = e.to_string()
        }
    }
    pub fn discussion(&mut self, post: bool) -> Res<()> {
        if !post {
            return self.exchange(None);
        }
        self.post_review(None)
    }
    fn post_review(&mut self, resolution: Option<(&str, bool)>) -> Res<()> {
        let author = self.panel.author.trim();
        let body = self.panel.msg.trim();
        if author.is_empty() || resolution.is_none() && body.is_empty() {
            return Err("Enter a name and a message.".into());
        }
        if author.chars().count() > 60 || body.chars().count() > 2000 {
            return Err("Use up to 60 characters for your name and 2,000 for a message.".into());
        }
        let pg = self.layout.lines[self.layout.at(self.cur)].page;
        let parent = resolution.map_or(self.review.reply.as_str(), |r| r.0);
        let m = Message {
            author: author.into(),
            body: if resolution.is_some() {
                String::new()
            } else {
                body.into()
            },
            at: storage::now() as u64,
            page: pg + 1,
            label: self.layout.labels[pg].clone(),
            line: Some(self.cur.0),
            quote: if resolution.is_none() && parent.is_empty() {
                self.p().text.chars().take(72).collect()
            } else {
                String::new()
            },
            parent: parent.into(),
            resolution: resolution.map(|v| v.1),
            ..Default::default()
        };
        self.exchange(Some(m))?;
        if resolution.is_none() {
            self.panel.msg.clear();
            self.review.reply.clear()
        }
        self.notice = String::new();
        Ok(())
    }
    fn exchange(&mut self, mut event: Option<Message>) -> Res<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let log = path.with_extension("flash.review.jsonl");
        let post = event.is_some();
        if !post && !log.try_exists()? {
            self.review.messages.clear();
            self.review.seen = None;
            self.review.problem.clear();
            return Ok(());
        }
        if log.is_symlink() {
            return Err("Invalid review file.".into());
        }
        let mut f = fs::OpenOptions::new()
            .read(true)
            .write(post)
            .create(post)
            .truncate(false)
            .open(&log)?;
        if post {
            f.try_lock()?
        } else {
            f.try_lock_shared()?
        }
        let len = f.metadata()?.len();
        if len > MAX_LOG {
            return Err("Archive this review log before adding comments.".into());
        }
        let mut text = String::new();
        f.read_to_string(&mut text)?;
        if let Some(m) = event.as_mut() {
            if !m.parent.is_empty() && !parse(&text).0.iter().any(|v| v.id == m.parent) {
                return Err("The thread was archived. Start a new comment.".into());
            }
            m.id = format!("{}-{len}", m.at);
            let mut entry = serde_json::to_string(m)?;
            if !text.is_empty() && !text.ends_with('\n') {
                entry.insert(0, '\n')
            }
            entry.push('\n');
            if len + entry.len() as u64 > MAX_LOG {
                return Err("Review log is full. Archive it before posting.".into());
            }
            f.seek(std::io::SeekFrom::End(0))?;
            f.write_all(entry.as_bytes())?;
            f.sync_data()?;
            text += &entry;
        }
        let (rows, skipped) = parse(&text);
        if !post
            && self.store.prefs.notify
            && self.panel.name != "Collaborate"
            && rows.len() > self.review.messages.len()
        {
            self.review.unread = true;
        }
        self.review.messages = rows;
        self.review.skipped = skipped;
        self.review.seen = signature(&log);
        self.review.problem.clear();
        Ok(())
    }
    pub fn review_ui(&mut self, ui: &mut Ui) {
        let Some(path) = self.path.clone() else {
            ui.label(
                "Save a .flash project on a shared drive, then have reviewers open that same file.",
            );
            if ui.button("Save project…").clicked() {
                self.save("flash", false);
            }
            return;
        };
        let mut result = Ok(());
        ui.horizontal(|ui| {
            ui.label(bold(if self.review.writer.is_some() {
                "You have the editing lock"
            } else {
                "Shared review"
            }));
            if ui
                .button("Copy path")
                .on_hover_text(path.display().to_string())
                .clicked()
            {
                ui.ctx().copy_text(path.display().to_string());
            }
            if ui.button("Refresh").clicked() {
                result = self.discussion(false);
                self.review.updated = modified(&path) != self.stamp;
            }
            if ui.button("Leave").clicked() {
                self.review = Default::default();
                self.panel("");
            }
        });
        ui.label("Open the same file on a shared drive. Saving publishes edits. Anyone with folder access can read comments and quoted lines.");
        ui.horizontal_wrapped(|ui| {
            if self.review.writer.is_some() {
                if ui.button("Publish changes").clicked() {
                    self.save("flash", false);
                }
                if ui
                    .add_enabled(!self.dirty, Button::new("Release lock"))
                    .on_disabled_hover_text("Publish your changes or save a copy first.")
                    .clicked()
                {
                    self.review.writer = None;
                    self.notice = "Editing lock released.".into();
                }
            } else if ui
                .button("Take editing lock")
                .on_hover_text(
                    "Prevent other writers from saving over this file until you release the lock.",
                )
                .clicked()
            {
                result = self.claim_writing()
            }
            if self.review.updated {
                ui.label("Draft changed on disk");
                if ui
                    .add_enabled(!self.dirty, Button::new("Load latest"))
                    .clicked()
                {
                    result = self.reload_shared()
                }
                if self.dirty && ui.button("Save a copy…").clicked() {
                    self.save("flash", true);
                }
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            let n = self.review.messages.len();
            ui.label(bold(format!(
                "{n} comment{}",
                if n == 1 { "" } else { "s" }
            )));
            ui.checkbox(&mut self.review.open_only, "Unresolved only");
        });
        let mut resolve = None;
        let mut go = None;
        let mut reply = None;
        let mut replies = std::collections::HashMap::<&str, Vec<&Message>>::new();
        for m in &self.review.messages {
            replies.entry(&m.parent).or_default().push(m);
        }
        ScrollArea::vertical()
            .id_salt("review-feed")
            .max_height(196.)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                if self.review.messages.is_empty() {
                    ui.label("Place the caret on a line and leave the first comment.");
                }
                for m in self
                    .review
                    .messages
                    .iter()
                    .filter(|m| m.parent.is_empty() && (!m.resolved || !self.review.open_only))
                {
                    ui.push_id(&m.id, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(bold(&m.author));
                            if ui.small_button(format!("Page {}", m.label)).clicked() {
                                go = Some(m.clone())
                            }
                            if ui.small_button("Reply").clicked() {
                                reply = Some(m.id.clone())
                            }
                            if ui
                                .small_button(if m.resolved { "Reopen" } else { "Resolve" })
                                .clicked()
                            {
                                resolve = Some((m.id.clone(), !m.resolved))
                            }
                        });
                        if !m.quote.is_empty() {
                            ui.weak(format!("“{}”", m.quote));
                        }
                        ui.label(&m.body);
                        if let Some(children) = replies.get(m.id.as_str()) {
                            ui.indent("replies", |ui| {
                                for r in children {
                                    ui.label(bold(&r.author));
                                    ui.label(&r.body);
                                }
                            });
                        }
                        ui.separator();
                    });
                }
            });
        if let Some(id) = reply {
            self.review.reply = id
        }
        if !self.review.reply.is_empty() {
            ui.horizontal(|ui| {
                if ui.small_button("Cancel reply").clicked() {
                    self.review.reply.clear()
                }
                if let Some(m) = self
                    .review
                    .messages
                    .iter()
                    .find(|m| m.id == self.review.reply)
                {
                    ui.label(format!("Replying to {}", m.author));
                }
            });
        }
        ui.add(
            TextEdit::singleline(&mut self.panel.author)
                .char_limit(60)
                .hint_text("Your display name"),
        );
        ui.add(
            TextEdit::multiline(&mut self.panel.msg)
                .desired_rows(2)
                .char_limit(2000)
                .hint_text("Add a comment or reply…"),
        );
        if welcome::button(
            ui,
            if self.review.reply.is_empty() {
                "Post comment"
            } else {
                "Send reply"
            },
            140.,
        )
        .clicked()
        {
            result = self.discussion(true)
        }
        if let Some((id, done)) = resolve {
            result = self.post_review(Some((&id, done)))
        }
        if let Some(m) = go {
            let i = m.line.unwrap_or_default();
            let found = if m.quote.is_empty() {
                None
            } else {
                self.doc
                    .paragraphs
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.text.starts_with(&m.quote))
                    .min_by_key(|(j, _)| j.abs_diff(i))
                    .map(|v| v.0)
            };
            if let Some(j) = found.or_else(|| {
                self.layout
                    .lines
                    .iter()
                    .find(|l| l.page + 1 == m.page)
                    .map(|l| l.i)
            }) {
                self.jump(j);
                self.panel("");
                if found.is_none() {
                    self.notice =
                        "Showing the original page. The quoted line may have moved.".into()
                }
            } else {
                self.notice = "Original location unavailable.".into()
            }
        }
        if let Err(e) = result {
            self.notice = e.to_string()
        }
        if !self.review.problem.is_empty() {
            ui.label(&self.review.problem);
        }
        if self.review.skipped > 0 {
            ui.label(format!(
                "Skipped {} unreadable review entries.",
                self.review.skipped
            ));
        }
    }
}
