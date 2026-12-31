use super::*;
use std::io::Write;
impl Studio {
    pub fn stop(&mut self) {
        if let Some(mut p) = self.voice.take() {
            let _ = p.kill();
            let _ = p.wait();
        }
    }
    pub fn speak(&mut self) {
        use std::os::windows::process::CommandExt;
        self.stop();
        let (a, b) = self.range();
        let s = if a == b {
            self.doc.paragraphs[a.0..]
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            self.doc.selection(a, b)
        };
        let cmd = "[Console]::InputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Speech; $v=New-Object System.Speech.Synthesis.SpeechSynthesizer; $v.Speak([Console]::In.ReadToEnd())";
        let exe = PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into()))
            .join("System32/WindowsPowerShell/v1.0/powershell.exe");
        match std::process::Command::new(exe)
            .args(["-NoProfile", "-NonInteractive", "-Command", cmd])
            .stdin(std::process::Stdio::piped())
            .creation_flags(0x08000000)
            .spawn()
        {
            Ok(mut p) => {
                if let Some(mut input) = p.stdin.take() {
                    std::thread::spawn(move || {
                        let _ = input.write_all(s.as_bytes());
                    });
                }
                self.voice = Some(p)
            }
            Err(e) => self.notice = e.to_string(),
        }
    }
    pub fn discussion(&mut self, post: bool) -> Res<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let log = path.with_extension("flash.review.jsonl");
        if !post && !log.exists() {
            self.panel.thread.clear();
            return Ok(());
        }
        if log.is_symlink() {
            return Err("Invalid review file.".into());
        }
        let mut f = fs::OpenOptions::new()
            .read(true)
            .append(post)
            .create(post)
            .open(&log)?;
        if post {
            f.try_lock()?
        } else {
            f.try_lock_shared()?
        }
        if f.metadata()?.len() > 4000000 {
            return Err("Archive this conversation to make room.".into());
        }
        if post {
            let name = self.panel.author.trim();
            let msg = self.panel.msg.trim();
            if msg.is_empty() || name.is_empty() {
                return Err("Add a name and message.".into());
            }
            writeln!(
                f,
                "{}",
                serde_json::json!({"author":name,"body":msg,"page":self.layout.page(self.cur.0)})
            )?;
            f.flush()?;
            self.panel.msg.clear();
        }
        use std::io::{Read, Seek};
        f.rewind()?;
        let mut s = String::new();
        f.read_to_string(&mut s)?;
        let previous = self.panel.thread.len();
        self.panel.thread.clear();
        for line in s.lines() {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                self.panel.thread += &format!(
                    "{}    •    p. {}\n{}\n\n",
                    v["author"].as_str().unwrap_or("Writer"),
                    v["page"],
                    v["body"].as_str().unwrap_or("")
                )
            }
        }
        if !post && self.store.prefs.notify && self.panel.thread.len() > previous {
            self.notice = "New review messages".into()
        }
        Ok(())
    }
    pub fn search(&mut self, all: bool, rename: bool) {
        let q = self.panel.find.clone();
        if q.is_empty() {
            return;
        }
        let t = q.to_ascii_lowercase();
        let replacement = self.panel.replace.clone();
        if all || rename {
            self.record(false);
            let mut count = 0;
            let mut at = self.cur.0;
            for i in 0..self.doc.paragraphs.len() {
                let p = &self.doc.paragraphs[i];
                if rename && (p.k() != 3 || p.name() != q.to_uppercase()) {
                    continue;
                }
                let ranges: Vec<_> = p
                    .text
                    .to_ascii_lowercase()
                    .match_indices(&t)
                    .map(|(off, _)| p.text[..off].chars().count())
                    .collect();
                for j in ranges.into_iter().rev() {
                    self.doc
                        .replace((i, j), (i, j + q.chars().count()), &replacement, false);
                    count += 1;
                    at = i;
                    if rename {
                        break;
                    }
                }
            }
            self.jump(at);
            self.changed();
            self.notice = format!("{count} replacements");
            return;
        }
        let (_, end) = self.range();
        let len = self.doc.paragraphs.len();
        for offset in 0..=len {
            let i = (end.0 + offset) % len;
            let start = if offset == 0 { end.1 } else { 0 };
            let text = self.doc.paragraphs[i]
                .part(start, usize::MAX)
                .to_ascii_lowercase();
            if let Some(b) = text.find(&t) {
                let j = text[..b].chars().count() + start;
                self.jump(i);
                self.anchor = (i, j);
                self.cur = (i, j + q.chars().count());
                self.notice.clear();
                return;
            }
        }
        self.notice = "No matches".into();
    }
    fn assistant(&mut self, ui: &mut Ui) {
        let items: Vec<_> = self
            .layout
            .issues
            .iter()
            .copied()
            .filter(|(_, n)| self.panel.enabled[*n])
            .collect();
        if let Some(&(i, n)) = items.get(self.panel.check) {
            ui.label(format!(
                "{} of {}   •   Page {}",
                self.panel.check + 1,
                items.len(),
                self.layout.page(i)
            ));
            ui.label(bold(RULES[n]));
            ui.label(
                self.doc.paragraphs[i]
                    .text
                    .chars()
                    .take(150)
                    .collect::<String>(),
            );
            ui.label(
                [
                    "Trim leading spaces",
                    "Remove the empty paragraph",
                    "Change to action or add dialogue manually",
                    "Join with previous dialogue",
                    "Change to action or add a character manually",
                    "Change to action or add a cue manually",
                    "Wrap the text in parentheses",
                ][n],
            );
            ui.horizontal(|ui| {
                if ui.button("Fix").clicked() {
                    self.record(false);
                    let ps = &mut self.doc.paragraphs;
                    match n {
                        0 => {
                            let trim = ps[i].text.chars().take_while(|c| c.is_whitespace()).count();
                            self.doc.replace((i, 0), (i, trim), "", false);
                        }
                        1 => {
                            if ps.len() > 1 {
                                ps.remove(i);
                            } else {
                                self.panel.check += 1
                            }
                        }
                        3 => {
                            let prev = ps[i - 1].len();
                            self.doc.replace((i - 1, prev), (i, 0), " ", false);
                        }
                        6 => {
                            let val = format!(
                                "({})",
                                ps[i].text.trim_start_matches('(').trim_end_matches(')')
                            );
                            ps[i].text = val;
                            ps[i].runs.clear();
                        }
                        _ => {
                            ps[i].kind = K[2].into();
                            ps[i].dual = false
                        }
                    }
                    self.jump(i);
                    self.doc.mark(self.cur.0);
                    self.changed();
                }
                if ui.button("Next").clicked() {
                    self.panel.check = (self.panel.check + 1) % items.len();
                    self.jump(items[self.panel.check].0)
                }
                if ui.button("Ignore").clicked() {
                    self.panel.check += 1
                }
                if ui.button("Show in script").clicked() {
                    self.jump(i);
                    self.panel("")
                }
            });
        } else {
            ui.label("Review complete.");
            if ui.button("Check again").clicked() {
                self.panel.check = 0
            }
        }
        ui.separator();
        ui.label(bold("Rules"));
        for (idx, s) in RULES.iter().enumerate() {
            if ui.checkbox(&mut self.panel.enabled[idx], *s).changed() {
                self.panel.check = 0
            }
        }
    }
    fn revisions(&mut self, ui: &mut Ui) -> bool {
        let d = &mut self.doc;
        let mut changed = ui.checkbox(&mut d.tracking, "Revision mode").changed();
        ui.label("Choose an active set to mark edited paragraphs.");
        let mut idx = d
            .sets
            .iter()
            .position(|r| r.name == d.active_set)
            .unwrap_or_default();
        ScrollArea::vertical().max_height(295.).show(ui, |ui| {
            for (j, s) in d.sets.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    if ui.radio(idx == j, "").clicked() {
                        d.active_set = s.name.clone();
                        idx = j;
                        changed = true
                    }
                    changed |= ui.color_edit_button_srgb(&mut s.color).changed();
                    let old = s.name.clone();
                    if ui
                        .add(TextEdit::singleline(&mut s.name).desired_width(246.))
                        .changed()
                    {
                        if idx == j {
                            d.active_set = s.name.clone()
                        }
                        for p in &mut d.paragraphs {
                            if !old.is_empty() && p.revision == old {
                                p.revision = s.name.clone()
                            }
                        }
                        changed = true;
                    }
                    ui.label("Mark");
                    changed |= ui
                        .add(TextEdit::singleline(&mut s.mark).desired_width(35.))
                        .changed();
                });
            }
        });
        ui.horizontal(|ui| {
            if ui.button("+ Add").clicked() {
                let n = d.sets.len();
                d.active_set = format!("Revision {}", n + 1);
                d.sets.push(Set {
                    name: d.active_set.clone(),
                    color: COLORS[n % 9],
                    mark: "*".into(),
                });
                changed = true;
            }
            if ui
                .add_enabled(d.sets.len() > 1, Button::new("Remove"))
                .clicked()
            {
                let old = d.sets.remove(idx);
                for p in &mut d.paragraphs {
                    if p.revision == old.name {
                        p.revision.clear()
                    }
                }
                idx = 0;
                d.active_set = d.sets[0].name.clone();
                changed = true
            }
            if ui.button("Move up").clicked() && idx > 0 {
                d.sets.swap(idx, idx - 1);
                changed = true
            }
            if ui.button("Move down").clicked() && idx + 1 < d.sets.len() {
                d.sets.swap(idx, idx + 1);
                changed = true
            }
        });
        changed |= ui
            .checkbox(&mut d.show_colors, "Show page colors")
            .changed();
        changed |= ui
            .checkbox(&mut d.active_only, "Show marks from active set only")
            .changed();
        changed
    }
    pub fn dialog(&mut self, ctx: &Context) {
        let name = self.panel.name.clone();
        if name == "Preferences" {
            self.preferences(ctx);
            return;
        }
        if name.is_empty() {
            return;
        }
        let i = self.panel.edit_idx.min(self.doc.paragraphs.len() - 1);
        let mut close = false;
        let mut changed = false;
        let mut proceed = None;
        let result = Modal::new(Id::new(("dialog", &name))).backdrop_color(Color32::from_black_alpha(45)).show(ctx, |ui| {
            ui.set_width(442.);
            ui.spacing_mut().item_spacing = vec2(8., 8.);
            ui.spacing_mut().text_edit_width = 420.;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(match name.as_str() {
                        "Assistant" => "Format Assistant",
                        "Revisions" => "Revision Sets",
                        "Find" => "Find and replace",
                        "Collaborate" => "Collaboration",
                        "Rename" => "Rename character",
                        _ => &name,
                    })
                    .font(font("Semibold", 18.)),
                );
                ui.with_layout(eg::Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("×").clicked() {
                        close = true
                    }
                });
            });
            ui.separator();
            ScrollArea::vertical().id_salt(("modal-body", &name)).max_height((ctx.screen_rect().height() - 150.).max(140.)).show(ui, |ui| match name.as_str() {
                "Save changes?" => {
                    ui.label(format!("Save changes to {} before continuing?", self.doc.title));
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() && self.save("flash", false) {
                            proceed = Some(self.pending.clone());
                            close = true
                        }
                        if ui.button("Discard").clicked() {
                            proceed = Some(self.pending.clone());
                            close = true
                        }
                        if ui.button("Cancel").clicked() {
                            close = true
                        }
                    });
                }
                "Recover backup?" => {
                    ui.label(&self.notice);
                    ui.label("The project could not be opened. A readable backup was found. Open it as an unsaved copy and save under a new name.");
                    if ui.button("Open backup copy").clicked()
                        && let Some(d) = self.store.restored.take()
                    {
                        self.reset(d, None);
                        self.changed();
                        self.notice = "Recovered a backup. Save a new copy.".into();
                        close = true;
                    }
                }
                "History" => self.versions_ui(ui),
                "Page Setup" => changed = self.page_options(ui),
                "Page locking" => {
                    ui.label(if self.doc.locked {
                        "Unlock and repaginate the draft? Existing locked labels will be removed."
                    } else {
                        "Lock the current page boundaries? Extra pages will receive lettered labels such as 2A. Unlock before rearranging scenes."
                    });
                    if ui.button(if self.doc.locked { "Unlock pages" } else { "Lock pages" }).clicked() {
                        self.record(false);
                        self.doc.page_lock(&self.layout, !self.doc.locked);
                        changed = true;
                        close = true
                    }
                }
                "Clear revision marks?" => {
                    ui.label("This clears all paragraph marks but keeps the revision sets.");
                    if ui.button("Clear all marks").clicked() && self.checkpoint("before-clear") {
                        self.record(false);
                        for p in &mut self.doc.paragraphs {
                            p.revision.clear()
                        }
                        changed = true;
                        close = true
                    }
                }
                "Delete beat?" => {
                    ui.label("Delete this beat and its links? You can undo this action.");
                    if ui.button("Delete beat").clicked() {
                        self.record(false);
                        self.remove_beat(self.panel.beat);
                        changed = true;
                        close = true
                    }
                }
                "Delete scene?" => {
                    ui.label("Remove this scene and its paragraphs? A copy will be saved to History.");
                    if ui.button("Delete scene").clicked() && self.checkpoint("deleted-scene") {
                        self.record(false);
                        let end = self.layout.scenes.iter().find(|&&s| s > i).copied().unwrap_or(self.doc.paragraphs.len());
                        self.doc.paragraphs.drain(i..end);
                        if self.doc.paragraphs.is_empty() {
                            self.doc.paragraphs.push(P::new(1, ""))
                        }
                        self.jump(i);
                        changed = true;
                        close = true
                    }
                }
                "Assistant" => self.assistant(ui),
                "Spelling" => self.spelling(ui),
                "Element settings" => {
                    let j = &mut self.panel.element;
                    ComboBox::from_id_salt("format-element").selected_text(K[*j]).width(200.).show_ui(ui, |ui| {
                        for (i, &name) in K[..11].iter().enumerate() {
                            ui.selectable_value(j, i, name);
                        }
                    });
                    let e = &mut self.doc.elements[*j];
                    ui.label("Margins measured from the left edge of Letter paper");
                    ui.horizontal(|ui| {
                        ui.label("Left");
                        changed |= ui.add(DragValue::new(&mut e.left).range(0.25..=e.right - 0.5).speed(0.05).suffix(" in")).changed();
                        ui.label("Right");
                        changed |= ui.add(DragValue::new(&mut e.right).range(e.left + 0.5..=8.25).speed(0.05).suffix(" in")).changed();
                    });
                    ui.horizontal(|ui| {
                        ui.label("Blank lines before");
                        changed |= ui.add(DragValue::new(&mut e.before).range(0..=6)).changed();
                    });
                    ui.horizontal(|ui| {
                        ui.label("After Enter");
                        ComboBox::from_id_salt("next-element").selected_text(K[e.next]).show_ui(ui, |ui| {
                            for (i, k) in K.iter().enumerate() {
                                changed |= ui.selectable_value(&mut e.next, i, *k).changed();
                            }
                        });
                    });
                    if ui.button("Restore this element").clicked() {
                        *e = defaults()[*j].clone();
                        changed = true
                    }
                }
                "Revisions" => changed = self.revisions(ui),
                "Title Page" => {
                    let d = &mut self.doc;
                    changed |= ui.checkbox(&mut d.cover, "Include title page in print, PDF and FDX").changed();
                    for (n, t) in [("Title", &mut d.title), ("Written by", &mut d.author)] {
                        ui.label(n);
                        changed |= ui.text_edit_singleline(t).changed();
                    }
                    ui.label("Contact information");
                    changed |= ui.text_edit_multiline(&mut d.contact).changed();
                }
                "ScriptNote" | "Tag" | "Alternate" | "Scene details" => {
                    let p = &mut self.doc.paragraphs[i];
                    ui.label(p.text.chars().take(120).collect::<String>());
                    match name.as_str() {
                        "ScriptNote" => {
                            ScrollArea::vertical().max_height(350.).show(ui, |ui| {
                                for (j, t) in std::iter::once(&mut p.note).chain(p.extra_notes.iter_mut()).enumerate() {
                                    ui.label(format!("Note {}", j + 1));
                                    changed |= ui.add(TextEdit::multiline(t).desired_rows(3).hint_text("Add a note to this paragraph…")).changed();
                                }
                            });
                            if ui.button("+ Add note").clicked() {
                                p.extra_notes.push(String::new());
                                changed = true
                            }
                        }
                        "Tag" => {
                            ui.label("Production tag, e.g. Props / Radio");
                            changed = ui.text_edit_singleline(&mut p.tag).changed()
                        }
                        "Alternate" => {
                            ui.label("Alternate lines");
                            if ui.button("+ Add alternative").clicked() {
                                p.alternatives.push(String::new());
                                changed = true
                            }
                            let mut use_line = None;
                            ScrollArea::vertical().max_height(260.).show(ui, |ui| {
                                for (j, t) in p.alternatives.iter_mut().enumerate() {
                                    ui.horizontal(|ui| {
                                        changed |= ui.add(TextEdit::singleline(t).desired_width(320.)).changed();
                                        if ui.button("Use").clicked() {
                                            use_line = Some(j)
                                        }
                                    });
                                }
                            });
                            if let Some(n) = use_line {
                                std::mem::swap(&mut p.text, &mut p.alternatives[n]);
                                p.runs.clear();
                                self.cur = (i, 0);
                                self.anchor = self.cur;
                                changed = true;
                            }
                        }
                        _ => {
                            if ui.text_edit_singleline(&mut p.text).changed() {
                                p.runs.clear();
                                changed = true
                            }
                            ui.label("Synopsis");
                            changed |= ui.text_edit_multiline(&mut p.summary).changed();
                            ui.horizontal(|ui| {
                                for (n, c) in COLORS.iter().enumerate() {
                                    if ui.add(Button::new("    ").fill(rgb(*c)).selected(p.color == n)).clicked() {
                                        p.color = n;
                                        changed = true
                                    }
                                }
                            });
                            if !self.doc.locked && ui.button("Delete scene…").clicked() {
                                self.panel("Delete scene?")
                            }
                        }
                    }
                }
                "Edit beat" => {
                    let idx = self.panel.beat;
                    let b = &mut self.doc.beats[idx];
                    ui.label("Beat title");
                    changed |= ui.text_edit_singleline(&mut b.title).changed();
                    changed |= ui.add(TextEdit::multiline(&mut b.body).desired_rows(5)).changed();
                    ui.horizontal(|ui| {
                        for c in COLORS.into_iter().chain([[255; 3]]) {
                            if ui.add(Button::new("   ").fill(rgb(c))).clicked() {
                                b.rgb = c;
                                changed = true
                            }
                        }
                        changed |= ui.color_edit_button_srgb(&mut b.rgb).changed();
                    });
                    ui.horizontal(|ui| {
                        ui.label("Page goal");
                        changed |= ui.add(DragValue::new(&mut b.first).range(0..=9999)).changed();
                        ui.label("to");
                        changed |= ui.add(DragValue::new(&mut b.last).range(0..=9999)).changed();
                        b.last = b.last.max(b.first);
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Connect…").clicked() {
                            self.link = Some(idx);
                            close = true
                        }
                        if ui.button("Delete beat").clicked() {
                            self.panel("Delete beat?")
                        }
                    });
                }
                "Numbering" => {
                    changed |= ui.checkbox(&mut self.doc.numbers, "Show scene numbers").changed();
                    ui.label("Override the automatic sequence where needed.");
                    ScrollArea::vertical().max_height(350.).show(ui, |ui| {
                        for (n, &j) in self.layout.scenes.iter().enumerate() {
                            let p = &mut self.doc.paragraphs[j];
                            ui.horizontal(|ui| {
                                changed |= ui.add(TextEdit::singleline(&mut p.scene_number).hint_text((n + 1).to_string()).desired_width(47.)).changed();
                                ui.add(Label::new(&p.text).truncate());
                            });
                        }
                    });
                    if ui.button("Reset to automatic numbering").clicked() {
                        for p in &mut self.doc.paragraphs {
                            p.scene_number.clear()
                        }
                        changed = true
                    }
                }
                "Go to" => {
                    ui.label("Page");
                    ui.text_edit_singleline(&mut self.panel.find);
                    if ui.button("Go").clicked()
                        && let Some(l) = self.layout.lines.iter().find(|l| self.layout.labels[l.page].eq_ignore_ascii_case(self.panel.find.trim()))
                    {
                        let (i, j) = (l.i, l.a);
                        self.jump(i);
                        self.pos((i, j), false);
                        close = true
                    }
                }
                "Find" | "Rename" => {
                    let ren = name == "Rename";
                    ui.label(if ren { "Current character" } else { "Find" });
                    ui.text_edit_singleline(&mut self.panel.find);
                    ui.label("Replace with");
                    ui.text_edit_singleline(&mut self.panel.replace);
                    ui.horizontal(|ui| {
                        if !ren && ui.button("Find next").clicked() {
                            self.search(false, false);
                            close = true
                        }
                        if ui.button(if ren { "Rename cues" } else { "Replace all" }).clicked() {
                            self.search(true, ren);
                            close = true
                        }
                    });
                }
                "Compare" => {
                    ui.label("Added (+) and removed (−) paragraphs");
                    ScrollArea::vertical().max_height(336.).show(ui, |ui| {
                        ui.label(&self.panel.compare);
                    });
                }
                "Sprint" => {
                    ui.horizontal(|ui| {
                        ui.label("Minutes");
                        ui.add(DragValue::new(&mut self.panel.minutes).range(1..=180));
                        if ui.button("Start").clicked() {
                            self.timer = Some(Instant::now() + Duration::from_secs(self.panel.minutes as u64 * 60));
                            close = true
                        }
                        if ui.button("Stop").clicked() {
                            self.timer = None;
                            close = true
                        }
                    });
                }
                "Collaborate" => {
                    ui.label("Shared-folder discussion. Messages are stored in a readable file beside the project. Coordinate script edits separately.");
                    if self.path.is_none() {
                        if ui.button("Save project first").clicked() {
                            self.save("flash", false);
                        }
                    } else {
                        if self.last_read.elapsed() > Duration::from_secs(3) {
                            if let Err(e) = self.discussion(false) {
                                self.notice = e.to_string()
                            }
                            self.last_read = Instant::now()
                        }
                        ScrollArea::vertical().max_height(222.).stick_to_bottom(true).show(ui, |ui| {
                            ui.label(&self.panel.thread);
                        });
                        ui.add(TextEdit::singleline(&mut self.panel.author).hint_text("Your name"));
                        ui.add(TextEdit::multiline(&mut self.panel.msg).hint_text("Write a message…"));
                        if ui.button("Send").clicked()
                            && let Err(e) = self.discussion(true)
                        {
                            self.notice = e.to_string()
                        }
                    }
                }
                "About" => {
                    ui.label("Flash Draft 0.5   •   Native Windows edition");
                    ui.label("An independent Rust screenplay editor. Use .flash for the complete project and export copies to exchange drafts.");
                }
                "Shortcuts" => {
                    for (k, t) in [
                        ("Ctrl+N / O / S", "New, open, save"),
                        ("Ctrl+Shift+S", "Save as"),
                        ("Ctrl+1 … 6", "Heading, action, character, parenthetical, dialogue, transition"),
                        ("Ctrl+7 / 8 / 9 / 0", "Shot, cast list, new act, general"),
                        ("Ctrl+Shift+9", "End of act"),
                        ("Tab / Enter", "Cycle element or accept a suggestion"),
                        ("Ctrl+B / I / U", "Style selection or paragraph"),
                        ("Ctrl+D / M", "Dual dialogue, note"),
                        ("Ctrl+F / G", "Find and replace, go to page"),
                        ("Ctrl+Z / Y", "Undo, redo"),
                        ("Ctrl+P", "Print or Microsoft Print to PDF"),
                        ("F7", "Windows spelling"),
                        ("F11 / Esc", "Focus mode, exit"),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(bold(k));
                            ui.label(t);
                        });
                    }
                    ui.separator();
                    for (j, &k) in self.store.prefs.shortcuts.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(bold(format!("F{}", j + 1)));
                            ui.label(if j == 2 && welcome::MACROS[k] == "Find" { "Find next" } else { welcome::MACROS[k] });
                        });
                    }
                    ui.weak("Change F1 through F4 in Preferences → Shortcuts.");
                }
                _ => {
                    assert!(!cfg!(test), "Unrecognized command {name}");
                    ui.label("This command is unavailable.");
                }
            });
            if !self.notice.is_empty() && (name == "Save changes?" || name == "History" || name == "Collaborate") {
                ui.label(&self.notice);
            }
            if name != "Save changes?" {
                ui.separator();
                ui.with_layout(eg::Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("   Done   ").clicked() {
                        close = true
                    }
                });
            }
        });
        if changed {
            if self.panel.name == "Edit beat" && close {
                self.panel("")
            }
            self.changed()
        }
        if close || result.should_close() {
            self.panel("");
            if let Some(a) = proceed {
                self.proceed(&a)
            } else {
                self.pending.clear();
                self.incoming = None
            }
        }
    }
    pub fn test_view(&mut self, ctx: &Context) {
        ctx.request_repaint();
        self.frame += 1;
        if self.frame > 500 {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        let shots = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| {
                    if let Event::Screenshot { image, .. } = e {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        });
        for img in shots {
            let pixels: Vec<_> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
            let name = if self.proof {
                "Preview".to_string()
            } else if self.tour.is_some() {
                "Tutorial".to_string()
            } else if self.start == welcome::Start::Welcome {
                "Welcome".to_string()
            } else if self.start == welcome::Start::Home {
                "Start".to_string()
            } else if self.panel.name.is_empty() {
                format!("{:?}", self.view)
            } else {
                self.panel.name.clone()
            };
            let dir = std::env::current_exe().unwrap().with_file_name(".preview");
            fs::create_dir_all(&dir).unwrap();
            image::save_buffer(
                dir.join(format!("{name}.png")),
                &pixels,
                img.width() as u32,
                img.height() as u32,
                image::ColorType::Rgba8,
            )
            .unwrap();
            match name.as_str() {
                "Welcome" => self.welcome_done(ctx, true),
                "Tutorial" => {
                    self.finish_tour();
                    self.start = welcome::Start::Home
                }
                "Start" => {
                    self.start = welcome::Start::Writing;
                    self.act("Preferences")
                }
                "Preferences" => self.panel(""),
                "Script" => {
                    assert!(self.doc.paragraphs.len() == 1 && self.p().text.is_empty());
                    let mut d = Doc::default();
                    d.paragraphs = vec![
                        P::new(1, "INT. RADIO STUDIO - MORNING"),
                        P::new(
                            2,
                            "A red light blinks. Voices from across India fill the room.",
                        ),
                    ];
                    for (name, words) in [
                        ("Hindi", "नमस्ते दुनिया"),
                        ("Tamil", "வணக்கம் உலகம்"),
                        ("Telugu", "నమస్కారం"),
                        ("Malayalam", "നമസ്കാരം"),
                        ("Kannada", "ನಮಸ್ಕಾರ"),
                        ("Bengali", "নমস্কার"),
                    ] {
                        d.paragraphs.extend([P::new(3, name), P::new(5, words)])
                    }
                    self.reset(d, None);
                    self.proof = true;
                }
                "Preview" => {
                    self.proof = false;
                    self.reset(Doc::sample(), None);
                    self.view = View::Beats
                }
                "Beats" => self.view = View::Cards,
                "Cards" => {
                    self.view = View::Script;
                    self.panel("Revisions")
                }
                "Revisions" => {
                    self.panel("");
                    self.dark = true;
                    self.view = View::Reports
                }
                _ => {
                    self.reset(Doc::default(), None);
                    self.insert("INT. TEST - DAY", false, false);
                    self.insert("\n", false, true);
                    assert_eq!(self.p().k(), 2);
                    self.insert("Rain.", false, false);
                    self.history(true);
                    assert_eq!(self.p().text, "");
                    self.history(false);
                    assert_eq!(self.p().text, "Rain.");
                    self.dirty = false;
                    fs::write(dir.join("result.txt"), "PASS").unwrap();
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
        if self.frame % 8 == 4 {
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
        }
    }
}
impl Drop for Studio {
    fn drop(&mut self) {
        if self.dirty && !self.preview {
            let _ = self
                .store
                .autosave(self.tour.as_ref().map_or(&self.doc, |t| &t.doc));
        }
        self.stop()
    }
}
