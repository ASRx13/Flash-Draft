use super::*;
use welcome::{LOCALES, MACROS};
const CATEGORIES: [&str; 9] = [
    "General",
    "Appearance",
    "Editor",
    "Screenplay",
    "Proofing",
    "Saving",
    "Collaboration",
    "Shortcuts",
    "About",
];
impl Studio {
    pub fn preferences(&mut self, ctx: &Context) {
        let mut apply = false;
        let mut cancel = false;
        let r = Modal::new("preferences".into()).show(ctx, |ui| {
            let w = (ctx.screen_rect().width() - 64.).clamp(390., 678.);
            ui.set_width(w);
            ui.spacing_mut().item_spacing = vec2(9., 9.);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Preferences").font(font("Semibold", 22.)));
                ui.with_layout(eg::Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("×").clicked() {
                        cancel = true
                    }
                });
            });
            ui.separator();
            let p = &mut self.draft_settings;
            let h = (ctx.screen_rect().height() - 175.).clamp(160., 375.);
            ScrollArea::vertical().max_height(h).auto_shrink([false, false]).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(135.);
                        for (n, k) in CATEGORIES.iter().enumerate() {
                            if ui.add_sized([130., 26.], Button::new(*k).frame(false).selected(self.category == n)).clicked() {
                                self.category = n
                            }
                        }
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.set_width(w - 180.);
                        ui.label(RichText::new(CATEGORIES[self.category]).font(font("Semibold", 18.)));
                        ui.add_space(6.);
                        match self.category {
                            0 => {
                                ui.label("Writer’s name");
                                ui.text_edit_singleline(&mut p.writer);
                                ui.checkbox(&mut p.center, "Show the start center after setup");
                                ui.checkbox(&mut p.remember, "Remember up to 12 recent files");
                                ui.checkbox(&mut p.show_nav, "Show the Navigator at startup");
                                ui.weak("Interface language is English. Choose a spelling language under Proofing.");
                            }
                            1 => {
                                ui.label("Theme");
                                welcome::theme_row(ui, p);
                                ui.label("Accent color");
                                ui.horizontal(|ui| {
                                    for (i, n) in ["Blue", "Violet", "Teal"].iter().enumerate() {
                                        ui.selectable_value(&mut p.accent, i, *n);
                                    }
                                });
                                ui.label("Interface scale");
                                ui.add(Slider::new(&mut p.scale, 0.85..=1.4).step_by(0.05).suffix("×"));
                                ui.label("Light mode paper");
                                ui.horizontal(|ui| {
                                    for (i, k) in ["White", "Ivory", "Mist"].iter().enumerate() {
                                        ui.selectable_value(&mut p.paper, i, *k);
                                    }
                                });
                            }
                            2 => {
                                ui.label("Editing font");
                                ui.horizontal(|ui| {
                                    ui.selectable_value(&mut p.font, 0, "Courier New");
                                    ui.selectable_value(&mut p.font, 1, "Consolas");
                                });
                                ui.weak("Print and PDF use the standard screenplay grid.");
                                ui.label("Page zoom");
                                ui.add(Slider::new(&mut p.zoom, 0.55..=1.65).step_by(0.05).suffix("×"));
                                ui.checkbox(&mut p.smart, "Suggest headings, characters and transitions");
                            }
                            3 => {
                                ui.label("Defaults for new documents");
                                ui.checkbox(&mut p.continueds, "Automatic character continuations");
                                ui.checkbox(&mut p.numbers, "Show scene numbers");
                                ui.label("Action and heading left margin");
                                ui.add(Slider::new(&mut p.margins, 0.75..=2.).step_by(0.05).suffix(" in"));
                                ui.label("Line spacing");
                                ui.add(Slider::new(&mut p.spacing, 1.0..=1.5).step_by(0.05).suffix("×"));
                                ui.weak("For this draft use Format → Settings and Document → Page Setup.");
                            }
                            4 => {
                                ui.label("Windows spelling language");
                                ComboBox::from_id_salt("locale").selected_text(&p.locale).show_ui(ui, |ui| {
                                    for code in LOCALES {
                                        ui.selectable_value(&mut p.locale, code.into(), code);
                                    }
                                });
                                ui.weak("Requires the corresponding Windows spelling pack. Press F7 to check a draft.");
                                ui.checkbox(&mut p.correct, "Correct common English typos on Space");
                                ui.label("Personal dictionary • one word per line");
                                ui.add(TextEdit::multiline(&mut p.dictionary).desired_rows(4));
                            }
                            5 => {
                                ui.label("Save a recovery copy every");
                                ui.add(Slider::new(&mut p.seconds, 1..=300).suffix(" seconds"));
                                ui.label("Keep the latest versions per project");
                                ui.add(Slider::new(&mut p.keep, 2..=100));
                                ui.label("Backup folder");
                                ui.add(Label::new(p.backup.clone().unwrap_or_else(|| self.store.base.join("Backups")).display().to_string()).wrap());
                                ui.horizontal(|ui| {
                                    if ui.button("Choose folder…").clicked()
                                        && let Some(path) = rfd::FileDialog::new().pick_folder()
                                    {
                                        p.backup = Some(path)
                                    }
                                    if ui.button("Use default").clicked() {
                                        p.backup = None
                                    }
                                });
                                ui.weak("Previous versions stay in the old location. File → History opens the current project's snapshots.");
                            }
                            6 => {
                                ui.label("Display name for shared-folder comments");
                                ui.add(TextEdit::singleline(&mut p.review_name).hint_text("Defaults to writer’s name"));
                                ui.checkbox(&mut p.notify, "Indicate new comments while reviewing");
                                ui.weak("Join a shared draft under Tools → Collaborate. Only the writer can publish while the writing lock is held.");
                            }
                            7 => {
                                ui.label("Custom quick actions");
                                for (j, v) in p.shortcuts.iter_mut().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(format!("F{}", j + 1));
                                        ComboBox::from_id_salt(("shortcut", j)).selected_text(MACROS[*v]).show_ui(ui, |ui| {
                                            for (k, name) in MACROS.iter().enumerate() {
                                                ui.selectable_value(v, k, *name);
                                            }
                                        });
                                    });
                                }
                                ui.weak("F3 normally finds the next match. This shortcut takes priority if you assign another action.");
                            }
                            _ => {
                                ui.label(bold(format!("Flash Draft {VERSION}")));
                                ui.label("Windows x64   •   Rust and egui");
                                ui.label("Independent screenplay editor. MIT licensed. Third-party libraries retain their own licenses.");
                                ui.label(format!("User data\n{}", self.store.base.display()));
                                ui.label("Updates are installed manually.");
                            }
                        }
                    });
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Restore defaults").clicked() {
                    let mut d = storage::Preferences::default();
                    d.onboarded = p.onboarded;
                    d.recent = p.recent.clone();
                    *p = d;
                }
                ui.with_layout(eg::Layout::right_to_left(Align::Center), |ui| {
                    apply = welcome::button(ui, "Save settings", 123.).clicked();
                    if ui.button("Cancel").clicked() {
                        cancel = true
                    }
                });
            });
        });
        if apply {
            self.draft_settings.normalize();
            self.store.prefs = self.draft_settings.clone();
            if !self.store.prefs.remember {
                self.store.prefs.recent.clear()
            }
            self.apply_prefs(ctx);
            self.persist();
        }
        if apply || cancel || r.should_close() {
            self.panel("")
        }
    }
    pub fn versions_ui(&mut self, ui: &mut Ui) {
        ui.label("Restore a draft or append a scene. Your current draft is backed up first. Save the result to make it permanent.");
        if ui.button("Save snapshot").clicked() && self.checkpoint("manual") {
            self.store.versions()
        }
        if self.store.versions.is_empty() {
            ui.label("No snapshots yet for this draft.");
            return;
        }
        let mut chosen = None;
        ScrollArea::vertical()
            .id_salt("version-list")
            .max_height(124.)
            .show(ui, |ui| {
                for (j, p) in self.store.versions.iter().enumerate() {
                    let name = p.file_stem().unwrap_or_default().to_string_lossy();
                    let tag = name.split('-').next_back().unwrap_or_default();
                    if ui
                        .selectable_label(
                            j == self.store.version_index,
                            format!(
                                "Version {}    •    {tag}    •    {}",
                                self.store.versions.len() - j,
                                storage::age(p)
                            ),
                        )
                        .on_hover_text(p.display().to_string())
                        .clicked()
                    {
                        chosen = Some(j)
                    }
                }
            });
        if let Some(j) = chosen {
            self.store.select(j)
        }
        let mut action = None;
        if let Some(doc) = &self.store.restored {
            ui.separator();
            ui.label(bold(&doc.title));
            ui.label(format!("{} paragraphs", doc.paragraphs.len()));
            if ui.button("Restore entire version").clicked() {
                action = Some(None)
            }
            ui.label("Append one scene");
            ScrollArea::vertical()
                .id_salt("old-scenes")
                .max_height(134.)
                .show(ui, |ui| {
                    for (i, p) in doc
                        .paragraphs
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| p.k() == 1)
                    {
                        if ui.button(format!("+   {}", p.shown())).clicked() {
                            action = Some(Some(i))
                        }
                    }
                });
        } else {
            ui.label("This snapshot cannot be read. Try another version.");
        }
        if let Some(scene) = action {
            self.restore(scene)
        }
    }
    pub fn page_options(&mut self, ui: &mut Ui) -> bool {
        let d = &mut self.doc;
        let mut changed = false;
        for (n, s) in [
            ("Header", &mut d.header),
            ("Footer", &mut d.footer),
            ("Watermark", &mut d.watermark),
        ] {
            ui.label(n);
            changed |= ui.add(TextEdit::singleline(s).char_limit(55)).changed()
        }
        ui.weak("Use {page} and {title} in headers and footers.");
        ui.label("Line spacing");
        changed |= ui
            .add(Slider::new(&mut d.line_spacing, 1.0..=1.5).step_by(0.05))
            .changed();
        ui.label("Character highlight");
        ComboBox::from_id_salt("highlight")
            .selected_text(if d.highlight.is_empty() {
                "None"
            } else {
                &d.highlight
            })
            .show_ui(ui, |ui| {
                changed |= ui
                    .selectable_value(&mut d.highlight, String::new(), "None")
                    .changed();
                for name in self.layout.cast.keys() {
                    changed |= ui
                        .selectable_value(&mut d.highlight, name.clone(), name)
                        .changed();
                }
            });
        changed
    }
}
