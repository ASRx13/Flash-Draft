use super::*;
use crate::shaping;
use unicode_segmentation::UnicodeSegmentation;
impl Studio {
    pub fn insert(&mut self, t: &str, typing: bool, enter: bool) {
        self.record(typing);
        let (a, b) = self.range();
        let mut start = a;
        let mut corrected = String::new();
        if self.store.prefs.correct && typing && t == " " && a == b {
            let prefix = self.p().part(0, a.1);
            let word = prefix.split_whitespace().last().unwrap_or_default();
            if prefix.ends_with(word)
                && let Some(fix) = match word {
                    "teh" => Some("the"),
                    "adn" => Some("and"),
                    "recieve" => Some("receive"),
                    "dont" => Some("don't"),
                    "im" => Some("I'm"),
                    _ => None,
                }
            {
                start.1 -= word.len();
                corrected = format!("{fix} ")
            }
        }
        self.cur = self.doc.replace(
            start,
            b,
            if corrected.is_empty() { t } else { &corrected },
            enter,
        );
        self.anchor = self.cur;
        self.scroll = true;
        self.changed();
        self.smart.clear();
        if self.store.prefs.smart && typing && self.cur.1 == self.p().len() && self.cur.1 > 0 {
            let p = self.p();
            let prefix = p.shown();
            let k = p.k();
            if matches!(k, 1 | 3 | 6) {
                let mut options: Vec<_> = self
                    .doc
                    .paragraphs
                    .iter()
                    .filter(|p| p.k() == k)
                    .map(P::shown)
                    .collect();
                let defs: &[&str] = match k {
                    1 => &["INT. ", "EXT. ", "INT./EXT. "],
                    3 => &[],
                    _ => &["CUT TO:", "DISSOLVE TO:", "FADE OUT."],
                };
                options.extend(defs.iter().map(|s| s.to_string()));
                if k == 1
                    && let Some((place, _)) = prefix.rsplit_once(" -")
                {
                    for v in ["DAY", "NIGHT", "MORNING", "LATER", "CONTINUOUS", "DUSK"] {
                        options.push(format!("{place} - {v}"));
                    }
                }
                if k == 3
                    && let Some((name, _)) = prefix.split_once('(')
                {
                    for v in ["V.O.", "O.S.", "CONT'D"] {
                        options.push(format!("{name}({v})"));
                    }
                }
                options.sort();
                options.dedup();
                self.smart = options
                    .into_iter()
                    .filter(|v| *v != prefix && v.starts_with(&prefix))
                    .take(6)
                    .collect();
                self.pick = 0;
            }
        }
    }
    fn accept(&mut self, n: usize) {
        let value = self.smart[n].clone();
        self.anchor = (self.cur.0, 0);
        self.insert(&value, false, false);
    }
    pub fn kind(&mut self, k: usize) {
        self.record(false);
        let (a, b) = self.range();
        for i in a.0..=b.0 {
            let p = &mut self.doc.paragraphs[i];
            p.kind = K[k].into();
            if k != 3 {
                p.dual = false
            }
            if k == 4 && p.text.is_empty() {
                p.text = "()".into();
                if a.0 == b.0 {
                    self.cur = (i, 1);
                    self.anchor = self.cur
                }
            } else if k != 4 && p.text == "()" {
                p.text.clear();
                p.runs.clear();
                self.cur = (i, 0);
                self.anchor = self.cur
            }
            self.doc.mark(i)
        }
        self.smart.clear();
        self.changed();
        self.scroll = true;
    }
    pub fn toggle(&mut self, s: &str) {
        let (a, b) = self.range();
        let on = !self.doc.paragraphs[a.0].fmt(a.1).contains(s);
        self.record(false);
        for i in a.0..=b.0 {
            let p = &mut self.doc.paragraphs[i];
            p.format(
                if a != b && i == a.0 { a.1 } else { 0 },
                if a != b && i == b.0 { b.1 } else { p.len() },
                s,
                on,
            );
            self.doc.mark(i)
        }
        self.changed()
    }
    pub fn clipboard(&mut self, cmd: &str) {
        if let Ok(mut clip) = arboard::Clipboard::new() {
            if cmd == "Paste" {
                if let Ok(t) = clip.get_text() {
                    self.insert(&t, false, false)
                }
            } else if self.anchor != self.cur {
                let (a, b) = self.range();
                if clip.set_text(self.doc.selection(a, b)).is_ok() && cmd == "Cut" {
                    self.insert("", false, false)
                }
            }
        } else {
            self.notice = "Clipboard unavailable".into()
        }
    }
    fn step(&self, forward: bool, word: bool) -> Pos {
        let (i, j) = self.cur;
        let p = self.p();
        if forward && j >= p.len() {
            return if i + 1 < self.doc.paragraphs.len() {
                (i + 1, 0)
            } else {
                self.cur
            };
        }
        if !forward && j == 0 {
            return if i > 0 {
                (i - 1, self.doc.paragraphs[i - 1].len())
            } else {
                self.cur
            };
        }
        if forward {
            let s = p.part(j, usize::MAX);
            let n = if word {
                s.len()
                    - s.trim_start_matches(|c: char| !c.is_whitespace())
                        .trim_start()
                        .len()
            } else {
                s.graphemes(true).next().map_or(0, str::len)
            };
            (i, j + s[..n].chars().count())
        } else {
            let s = p.part(0, j);
            let n = if word {
                s.trim_end()
                    .trim_end_matches(|c: char| !c.is_whitespace())
                    .chars()
                    .count()
            } else {
                s.graphemes(true)
                    .next_back()
                    .map_or(0, |s| j.saturating_sub(s.chars().count()))
            };
            (i, n)
        }
    }
    pub fn keys(&mut self, ctx: &Context) {
        for ev in ctx.input(|i| i.events.clone()) {
            if !self.panel.name.is_empty() {
                return;
            }
            if let Event::Key {
                key,
                pressed: true,
                modifiers: m,
                ..
            } = ev
            {
                if key == Key::Escape {
                    if !self.smart.is_empty() {
                        self.smart.clear()
                    } else if self.focus {
                        self.focus = false
                    } else if self.link.is_some() {
                        self.link = None
                    } else {
                        self.view = View::Script
                    }
                    continue;
                }
                if let Some(j) = [Key::F1, Key::F2, Key::F3, Key::F4]
                    .iter()
                    .position(|k| k == &key)
                {
                    let command = welcome::MACROS[self.store.prefs.shortcuts[j]];
                    if j != 2 || command != "Find" {
                        self.act(command);
                        continue;
                    }
                }
                if key == Key::F3 {
                    if self.panel.find.is_empty() {
                        self.act("Find")
                    } else {
                        self.search(false, false)
                    }
                    continue;
                }
                if key == Key::F7 {
                    self.act("Spelling");
                    continue;
                }
                if key == Key::F11 {
                    self.focus = !self.focus;
                    continue;
                }
                if (m.ctrl || m.command) && !m.alt {
                    let action = match key {
                        Key::S if m.shift => "Save As",
                        Key::S => "Save",
                        Key::O => "Open",
                        Key::N => "New",
                        Key::Z if m.shift => "Redo",
                        Key::Z => "Undo",
                        Key::Y => "Redo",
                        Key::P => "Print",
                        Key::F => "Find",
                        Key::M => "ScriptNote",
                        Key::D => "Dual",
                        Key::I => "Italic",
                        Key::U => "Underline",
                        Key::B => "Bold",
                        Key::A => "Select All",
                        Key::G => "Go to",
                        _ => "",
                    };
                    if !action.is_empty() {
                        self.act(action);
                        continue;
                    }
                    if let Some(n) = [
                        Key::Num0,
                        Key::Num1,
                        Key::Num2,
                        Key::Num3,
                        Key::Num4,
                        Key::Num5,
                        Key::Num6,
                        Key::Num7,
                        Key::Num8,
                        Key::Num9,
                    ]
                    .iter()
                    .position(|&k| k == key)
                    {
                        if self.view == View::Script {
                            self.kind(if n == 9 && m.shift { 10 } else { n })
                        }
                        continue;
                    }
                }
            }
            if self.view != View::Script {
                continue;
            }
            match ev {
                Event::Copy => self.clipboard("Copy"),
                Event::Cut => self.clipboard("Cut"),
                Event::Paste(t) => self.insert(&t, false, false),
                Event::Ime(ImeEvent::Preedit(t)) => self.preedit = t,
                Event::Ime(ImeEvent::Commit(t)) => {
                    self.preedit.clear();
                    self.insert(&t, true, false)
                }
                Event::Ime(ImeEvent::Disabled) => self.preedit.clear(),
                Event::Text(t) if !t.is_empty() && t != "\t" && t != "\n" => {
                    self.insert(&t, true, false)
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers: m,
                    ..
                } => {
                    let (i, j) = self.cur;
                    let n = self.layout.at(self.cur);
                    let l = &self.layout.lines[n];
                    let k = self.p().k();
                    if !self.smart.is_empty() {
                        match key {
                            Key::Tab | Key::Enter => {
                                self.accept(self.pick);
                                continue;
                            }
                            Key::ArrowDown => {
                                self.pick = (self.pick + 1) % self.smart.len();
                                continue;
                            }
                            Key::ArrowUp => {
                                self.pick = (self.pick + self.smart.len() - 1) % self.smart.len();
                                continue;
                            }
                            _ => {}
                        }
                    }
                    let dest = match key {
                        Key::ArrowLeft | Key::ArrowRight => {
                            let f = key == Key::ArrowRight;
                            if !m.shift && self.anchor != self.cur {
                                if f { self.range().1 } else { self.range().0 }
                            } else {
                                self.step(f, m.ctrl || m.command)
                            }
                        }
                        Key::Home if m.ctrl || m.command => (0, 0),
                        Key::End if m.ctrl || m.command => (
                            self.doc.paragraphs.len() - 1,
                            self.doc.paragraphs.last().unwrap().len(),
                        ),
                        Key::Home => (i, l.a),
                        Key::End => (i, l.b.saturating_sub(usize::from(l.b < self.p().len()))),
                        Key::ArrowDown | Key::ArrowUp | Key::PageDown | Key::PageUp => {
                            let delta = match key {
                                Key::ArrowDown => 1,
                                Key::ArrowUp => -1,
                                Key::PageDown => 40,
                                _ => -40,
                            };
                            let to = &self.layout.lines[n
                                .saturating_add_signed(delta)
                                .min(self.layout.lines.len() - 1)];
                            (
                                to.i,
                                (to.a + j - l.a).min(to.b.saturating_sub(usize::from(
                                    to.b < self.doc.paragraphs[to.i].len(),
                                ))),
                            )
                        }
                        Key::Enter => {
                            if k == 4
                                && self.p().part(j, usize::MAX) == ")"
                                && self.cur == self.anchor
                            {
                                self.pos((i, j + 1), false)
                            }
                            if self.p().text.is_empty() && matches!(k, 2 | 11) {
                                self.kind(if k == 2 { 3 } else { 1 })
                            } else {
                                self.insert("\n", false, true)
                            }
                            continue;
                        }
                        Key::Tab => {
                            self.kind(if m.shift {
                                (k + 15) % 16
                            } else {
                                match k {
                                    2 => 3,
                                    3 | 5 => 4,
                                    4 => 5,
                                    6 => 1,
                                    _ => 2,
                                }
                            });
                            continue;
                        }
                        Key::Delete | Key::Backspace => {
                            if self.cur == self.anchor {
                                self.cur = self.step(key == Key::Delete, m.ctrl || m.command)
                            }
                            if self.cur != self.anchor {
                                self.insert("", false, false)
                            }
                            continue;
                        }
                        _ => continue,
                    };
                    let at = shaping::boundary(&self.doc.paragraphs[dest.0].text, dest.1);
                    self.pos((dest.0, at), m.shift);
                    self.scroll = true;
                }
                _ => {}
            }
        }
    }
    pub fn script(&mut self, ui: &mut Ui) {
        if self.split == 0 {
            self.sheet(ui, true);
            return;
        }
        let r = ui.available_rect_before_wrap();
        let mut a = r;
        let mut b = r;
        if self.split == 1 {
            a.max.x = r.center().x - 2.;
            b.min.x = r.center().x + 2.;
        } else {
            a.max.y = r.center().y - 2.;
            b.min.y = r.center().y + 2.;
        }
        for (i, rect) in [a, b].into_iter().enumerate() {
            ui.scope_builder(UiBuilder::new().max_rect(rect).id_salt(i), |ui| {
                ui.set_clip_rect(rect);
                self.sheet(ui, self.swap == (i == 1));
            });
        }
    }
    fn sheet(&mut self, ui: &mut Ui, primary: bool) {
        let z = if self.split == 1 {
            self.zoom.min((ui.available_width() - 30.) / 816.)
        } else {
            self.zoom
        };
        let width = 816. * z;
        let mut pointer = None;
        let mut selection = None;
        let mut cmd = None;
        let mut suggest = None;
        let mut scroll = ScrollArea::both()
            .id_salt(("page", primary))
            .auto_shrink([false, false])
            .drag_to_scroll(false);
        let target = self.layout.at(self.cur);
        let caret = &self.layout.lines[target];
        if self.scroll && primary {
            let y = (caret.page as f32 * 1074. + caret.y) * z;
            let height = ui.available_height();
            let id = ui.make_persistent_id(Id::new(("page", primary)));
            let off = eg::scroll_area::State::load(ui.ctx(), id)
                .unwrap_or_default()
                .offset
                .y;
            if y < off + 10. || y > off + height - 65. {
                scroll = scroll.vertical_scroll_offset((y - height * 0.41).max(0.));
            }
            self.scroll = false;
        }
        scroll.show_viewport(ui, |ui, vp| {
            let (size, resp) = ui.allocate_exact_size(
                vec2(
                    ui.available_width().max(width + 34.),
                    self.layout.pages as f32 * 1074. * z + 16.,
                ),
                Sense::click_and_drag(),
            );
            let start = pos2(size.center().x - width / 2., size.top() + 15.);
            let mut page_painter = ui.painter().clone();
            if self.tour.is_some() {
                page_painter.set_fade_to_color(None);
            }
            let painter = &page_painter;
            let dark = self.dark;
            let ink = if dark {
                rgb([232, 232, 234])
            } else {
                rgb([25, 25, 28])
            };
            let first = (vp.top() / (1074. * z)).max(0.) as usize;
            let last = (vp.bottom() / (1074. * z)) as usize + 1;
            let base = |page: usize| start + vec2(0., page as f32 * 1074. * z);
            for page in first..last.min(self.layout.pages) {
                let r = Rect::from_min_size(base(page), vec2(width, 1056. * z));
                painter.rect_filled(
                    r.expand(1.).translate(vec2(1., 2.)),
                    0,
                    Color32::from_black_alpha(32),
                );
                painter.rect_filled(
                    r,
                    0,
                    if dark {
                        rgb([44, 45, 50])
                    } else {
                        [Color32::WHITE, rgb([255, 251, 238]), rgb([241, 248, 251])]
                            [self.store.prefs.paper]
                    },
                );
                for (text, y) in [(&self.doc.header, 48.), (&self.doc.footer, 987.)] {
                    if !text.is_empty() {
                        let label = print::expand(text, &self.doc, &self.layout.labels[page]);
                        shaping::paint(
                            painter,
                            base(page) + vec2(144., y) * z,
                            &label,
                            font("Page", 16. * z),
                            ink,
                            z,
                        )
                    }
                }
                if let Some(c) = self.layout.tint.get(&page) {
                    painter.rect_filled(
                        Rect::from_min_size(r.min, vec2(22. * z, r.height())),
                        0,
                        rgb(*c),
                    );
                }
                if page > 0 {
                    painter.text(
                        base(page) + vec2(717., 49.) * z,
                        Align2::RIGHT_TOP,
                        format!("{}.", self.layout.labels[page]),
                        font("Page", 16. * z),
                        ink,
                    );
                }
            }
            for (page, y, text) in &self.layout.markers {
                if *page >= first && *page < last {
                    painter.text(
                        base(*page) + vec2(336., *y) * z,
                        Align2::LEFT_TOP,
                        text,
                        font("Page", 16. * z),
                        ink,
                    );
                }
            }
            let (a, b) = self.range();
            let lo = self.layout.lines.partition_point(|l| l.page < first);
            let hi = self.layout.lines.partition_point(|l| l.page < last);
            let cw = 9.6 * z;
            let linepos = |l: &Line| base(l.page) + vec2(l.x, l.y) * z;
            let first_line = self.layout.lines[lo.min(self.layout.lines.len() - 1)].i;
            let outlines = &self.layout.outlines;
            let count = outlines.partition_point(|i| *i < first_line);
            let mut level = outlines[..count]
                .last()
                .map_or(0, |i| self.doc.paragraphs[*i].k() - 11);
            for n in lo..hi {
                let l = &self.layout.lines[n];
                let at = linepos(l);
                let p = &self.doc.paragraphs[l.i];
                let k = p.k();
                if k >= 12 {
                    level = k - 11
                }
                if at.y < ui.clip_rect().top() - 25. || at.y > ui.clip_rect().bottom() {
                    continue;
                }
                let origin = base(l.page);
                for j in 0..level {
                    let pt = pos2(origin.x + (67. + 22. * j as f32) * z, at.y);
                    painter.line_segment(
                        [
                            pt - vec2(0., if l.y > 96. { 33. * z } else { 0. }),
                            pt + vec2(0., 16. * z),
                        ],
                        (1.8 * z, rgb(COLORS[[3, 7, 4, 0][j]])),
                    );
                }
                if l.a == 0 {
                    if k == 1 && self.doc.numbers {
                        let number = if p.scene_number.is_empty() {
                            (self.layout.scenes.partition_point(|&i| i < l.i) + 1).to_string()
                        } else {
                            p.scene_number.clone()
                        };
                        for x in [97., 747.] {
                            painter.text(
                                pos2(origin.x + x * z, at.y),
                                Align2::LEFT_TOP,
                                &number,
                                font("Page", 16. * z),
                                ink,
                            );
                        }
                    }
                    if p.notes().next().is_some() {
                        let r = Rect::from_min_size(
                            pos2(origin.x + 777. * z, at.y),
                            vec2(17., 14.) * z,
                        );
                        painter.rect_filled(r, 2, rgb([47, 122, 178]));
                        painter.text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            p.notes().count(),
                            font("Semibold", 10. * z),
                            Color32::WHITE,
                        );
                        if ui
                            .interact(r, ui.id().with(("note", n)), Sense::click())
                            .on_hover_text(p.notes().cloned().collect::<Vec<_>>().join("\n"))
                            .clicked()
                        {
                            cmd = Some(l.i)
                        }
                    }
                }
                if !p.revision.is_empty()
                    && (!self.doc.active_only || p.revision == self.doc.active_set)
                {
                    let mark = self
                        .doc
                        .sets
                        .iter()
                        .find(|s| s.name == p.revision)
                        .map(|s| s.mark.as_str())
                        .unwrap_or("*");
                    painter.text(
                        pos2(origin.x + 759. * z, at.y),
                        Align2::LEFT_TOP,
                        mark,
                        font("Page", 15. * z),
                        ink,
                    );
                }
                let val = p.part(l.a, l.b);
                let val = if matches!(k, 1 | 3 | 6 | 7 | 9 | 10) {
                    val.to_ascii_uppercase()
                } else {
                    val
                };
                let stops = shaping::offsets(&val);
                let xat = |i: usize| stops[i - l.a] * z;
                let chars: Vec<_> = val.chars().collect();
                let mut j = l.a;
                while j < l.b {
                    let active = a <= (l.i, j) && (l.i, j) < b;
                    let fmt = p.fmt(j);
                    let mut end = j + 1;
                    while end < l.b
                        && p.fmt(end) == fmt
                        && active == (a <= (l.i, end) && (l.i, end) < b)
                    {
                        end += 1;
                    }
                    let pos = at + vec2(xat(j), 0.);
                    let r = Rect::from_min_size(pos, vec2(xat(end) - xat(j), 17. * z));
                    if active {
                        painter.rect_filled(r, 0, if dark { ACCENT } else { rgb([25, 43, 67]) });
                    } else if fmt.contains("Highlight") || self.doc.highlighted(l.i) {
                        painter.rect_filled(r, 0, rgb([255, 236, 137]));
                    }
                    let color = if active {
                        Color32::WHITE
                    } else if fmt.contains("Highlight") || self.doc.highlighted(l.i) {
                        Color32::BLACK
                    } else if k >= 11 {
                        if dark {
                            rgb([176, 192, 251])
                        } else {
                            rgb([76, 94, 159])
                        }
                    } else {
                        ink
                    };
                    let weight = match (
                        fmt.contains("Bold") || matches!(k, 9 | 10 | 12..=15),
                        fmt.contains("Italic"),
                    ) {
                        (true, true) => "BoldItalic",
                        (true, false) => "Bold",
                        (false, true) => "Italic",
                        _ => "Page",
                    };
                    let t = chars[j - l.a..end - l.a].iter().collect::<String>();
                    let f = if k >= 11 {
                        font(if k > 11 { "Semibold" } else { "UI" }, 15. * z)
                    } else {
                        if weight == "Page" && self.store.prefs.font == 1 {
                            font("Mono", 17.5 * z)
                        } else {
                            font(weight, 16. * z)
                        }
                    };
                    shaping::paint(painter, pos, &t, f, color, z);
                    for (name, y) in [("Underline", 16.), ("Strikeout", 9.)] {
                        if fmt.contains(name) || name == "Underline" && matches!(k, 9 | 10) {
                            painter.line_segment(
                                [pos + vec2(0., y * z), pos + vec2(r.width(), y * z)],
                                (1., color),
                            );
                        }
                    }
                    j = end;
                }
                if !l.label.is_empty() {
                    painter.text(
                        at + vec2(xat(l.b), 0.),
                        Align2::LEFT_TOP,
                        &l.label,
                        font("Page", 16. * z),
                        ink,
                    );
                }
                if primary
                    && n == target
                    && a == b
                    && self.panel.name.is_empty()
                    && !ui.ctx().wants_keyboard_input()
                {
                    let c = at + vec2(xat(self.cur.1), 0.);
                    let r = Rect::from_min_size(c, vec2(1.5, 17. * z));
                    painter.rect_filled(r, 0, if dark { Color32::WHITE } else { ACCENT });
                    ui.ctx().output_mut(|o| {
                        o.ime = Some(eg::output::IMEOutput {
                            rect: size,
                            cursor_rect: r,
                        })
                    });
                    if p.text.is_empty() && self.doc.paragraphs.len() == 1 {
                        painter.text(
                            c + vec2(5., 0.),
                            Align2::LEFT_TOP,
                            "INT. LOCATION - DAY",
                            font("Page", 16. * z),
                            Color32::GRAY,
                        );
                    }
                    if !self.preedit.is_empty() {
                        shaping::paint(painter, c, &self.preedit, font("UI", 16. * z), ACCENT, z);
                    }
                    if !self.smart.is_empty() {
                        suggest = Some(c + vec2(0., 20. * z));
                    }
                }
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Text)
            }
            if self.panel.name.is_empty()
                && (resp.clicked()
                    || resp.secondary_clicked()
                    || resp.dragged()
                    || resp.double_clicked())
                && let Some(pt) = resp.interact_pointer_pos()
            {
                let mut near = lo;
                let mut best = f32::MAX;
                for n in lo..hi {
                    let l = &self.layout.lines[n];
                    let pos = linepos(l);
                    let diff = (pt.y - pos.y - 8. * z).abs()
                        + (pos.x - pt.x).max(0.) * 0.012
                        + (pt.x - pos.x - (l.b - l.a) as f32 * cw).max(0.) * 0.012;
                    if diff < best {
                        best = diff;
                        near = n
                    }
                }
                if let Some(l) = self.layout.lines.get(near) {
                    let hit = (
                        l.i,
                        l.a + shaping::hit(
                            &self.doc.paragraphs[l.i].part(l.a, l.b),
                            (pt.x - linepos(l).x) / z,
                        ),
                    );
                    if !resp.secondary_clicked() || hit < a || hit > b || a == b {
                        pointer = Some((
                            hit,
                            resp.dragged() && !resp.drag_started()
                                || ui.input(|i| i.modifiers.shift),
                            resp.double_clicked(),
                        ));
                    }
                }
            }
            if resp
                .context_menu(|ui| {
                    for x in ["Cut", "Copy", "Paste", "ScriptNote"] {
                        if ui.button(x).clicked() {
                            selection = Some(x);
                            ui.close_menu();
                        }
                    }
                    ui.menu_button("Style", |ui| {
                        for x in ["Bold", "Italic", "Underline", "Strikeout", "Highlight"] {
                            if ui.button(x).clicked() {
                                selection = Some(x);
                                ui.close_menu();
                            }
                        }
                    });
                    ui.menu_button("Change Element To", |ui| {
                        for x in K {
                            if ui.button(x).clicked() {
                                selection = Some(x);
                                ui.close_menu();
                            }
                        }
                    });
                })
                .is_some()
            {
                self.context = true
            }
        });
        if let Some((pos, shift, double)) = pointer {
            self.pos(pos, shift);
            if double {
                let t: Vec<_> = self.p().text.chars().collect();
                while self.anchor.1 > 0 && !t[self.anchor.1 - 1].is_whitespace() {
                    self.anchor.1 -= 1
                }
                while self.cur.1 < t.len() && !t[self.cur.1].is_whitespace() {
                    self.cur.1 += 1
                }
            }
        }
        if let Some(i) = cmd {
            self.jump(i);
            self.panel("ScriptNote")
        }
        if let Some(s) = selection {
            if let Some(k) = K.iter().position(|t| *t == s) {
                self.kind(k)
            } else {
                self.act(s)
            }
        }
        if let Some(c) = suggest {
            let mut choice = None;
            Area::new("suggest".into())
                .order(Order::Foreground)
                .fixed_pos(c)
                .show(ui.ctx(), |ui| {
                    Frame::popup(ui.style()).show(ui, |ui| {
                        for (n, t) in self.smart.iter().enumerate() {
                            if ui.selectable_label(self.pick == n, t).clicked() {
                                choice = Some(n)
                            }
                        }
                    });
                });
            if let Some(n) = choice {
                self.accept(n)
            }
        }
    }
}
