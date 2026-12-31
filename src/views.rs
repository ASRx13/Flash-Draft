use super::*;
use crate::ui::REPORTS;
fn textblock(p: &Painter, rect: Rect, s: &str, size: f32, color: Color32, heavy: bool) {
    let g = p.layout(
        s.into(),
        font(if heavy { "Semibold" } else { "UI" }, size),
        color,
        rect.width().max(12.),
    );
    p.with_clip_rect(rect.intersect(p.clip_rect()))
        .galley(rect.min, g, color);
}
impl Studio {
    pub fn cards(&mut self, ui: &mut Ui) {
        let cards = self.view == View::Cards;
        Frame::NONE
            .fill(ui.visuals().panel_fill)
            .inner_margin(8)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(bold(if cards { "Index Cards" } else { "Scene View" }));
                    ui.separator();
                    ui.label("Drag to reorder scenes   •   Double-click to open");
                    if ui.button("+  Add scene").clicked() {
                        self.act("Add Scene")
                    }
                    ui.set_min_width(ui.available_width());
                });
            });
        let mut go = None;
        let mut edit = None;
        let mut drop = None;
        ScrollArea::vertical()
            .id_salt("cards")
            .drag_to_scroll(false)
            .show(ui, |ui| {
                let cols = if cards {
                    ((ui.available_width() / 292.) as usize).max(1)
                } else {
                    1
                };
                let w = (ui.available_width() - 36.) / cols as f32;
                let h = if cards { 182. } else { 80. };
                let (r, _) = ui.allocate_exact_size(
                    vec2(
                        ui.available_width(),
                        36. + h * self.layout.scenes.len().div_ceil(cols) as f32,
                    ),
                    Sense::hover(),
                );
                for (n, &i) in self.layout.scenes.iter().enumerate() {
                    let rect = Rect::from_min_size(
                        r.min + vec2(18. + (n % cols) as f32 * w, 18. + (n / cols) as f32 * h),
                        vec2(w - 12., h - 12.),
                    );
                    let res = ui.interact(rect, ui.id().with(n), Sense::click_and_drag());
                    let p = &self.doc.paragraphs[i];
                    let ink = ui.visuals().strong_text_color();
                    let mut painter = ui.painter_at(rect);
                    if self.tour.is_some() {
                        painter.set_fade_to_color(None);
                    }
                    painter.rect_filled(rect, 4, ui.visuals().panel_fill);
                    painter.rect_filled(
                        Rect::from_min_size(rect.min, vec2(6., rect.height())),
                        1,
                        rgb(COLORS[p.color % 9]),
                    );
                    let pt = rect.min + vec2(17., 8.);
                    painter.text(
                        pt,
                        Align2::LEFT_TOP,
                        format!("{:02}     /     p. {}", n + 1, self.layout.page(i)),
                        font("Semibold", 12.),
                        ui.visuals().text_color(),
                    );
                    let end = self
                        .layout
                        .scenes
                        .get(n + 1)
                        .copied()
                        .unwrap_or(self.doc.paragraphs.len());
                    let excerpt = if p.summary.is_empty() {
                        self.doc.paragraphs[i + 1..end]
                            .iter()
                            .map(|p| p.text.as_str())
                            .collect::<Vec<_>>()
                            .join(" ")
                    } else {
                        p.summary.clone()
                    };
                    let t = pt + vec2(0., 22.);
                    textblock(
                        &painter,
                        Rect::from_min_size(
                            t,
                            vec2(
                                if cards { w - 42. } else { w * 0.37 },
                                if cards { 42. } else { 30. },
                            ),
                        ),
                        &p.shown(),
                        15.,
                        ink,
                        true,
                    );
                    textblock(
                        &painter,
                        Rect::from_min_max(
                            if cards {
                                pt + vec2(0., 64.)
                            } else {
                                pt + vec2(w * 0.39, 3.)
                            },
                            rect.max - vec2(18., 9.),
                        ),
                        &excerpt,
                        14.,
                        ui.visuals().text_color(),
                        false,
                    );
                    if ui
                        .put(
                            Rect::from_min_size(rect.right_top() + vec2(-50., 5.), vec2(42., 22.)),
                            Button::new("Edit").small(),
                        )
                        .clicked()
                    {
                        edit = Some(i)
                    }
                    if res.double_clicked() {
                        go = Some(i)
                    } else if res.drag_started() {
                        self.drag = Some(n)
                    }
                    if let Some(from) = self.drag
                        && res.contains_pointer()
                    {
                        painter.rect_stroke(rect, 3, (2., ACCENT), StrokeKind::Inside);
                        if ui.input(|i| i.pointer.any_released()) {
                            drop = Some((from, n))
                        }
                    }
                }
            });
        if ui.input(|i| i.pointer.any_released()) {
            self.drag = None
        }
        if drop.is_some() && self.doc.locked {
            self.notice = "Unlock pages before moving scenes.".into();
            drop = None;
        }
        if let Some((from, to)) = drop
            && from != to
            && from < self.layout.scenes.len()
        {
            self.record(false);
            let i = self.doc.reorder(&self.layout.scenes, from, to);
            self.pos((i, 0), false);
            self.changed()
        }
        if let Some(i) = go {
            self.jump(i)
        }
        if let Some(i) = edit {
            self.pos((i, 0), false);
            self.act("Scene details")
        }
    }
    pub fn board(&mut self, ui: &mut Ui) {
        Frame::NONE.fill(ui.visuals().panel_fill).inner_margin(8).show(ui,|ui|{ui.horizontal(|ui|{
 ui.label(bold("Beat Board"));ui.separator();if ui.button("+  Add beat").clicked(){self.act("Add Beat")}
 if ui.button("Arrange").clicked(){self.record(false);for (n,b) in self.doc.beats.iter_mut().enumerate(){b.x=26.+(n%4) as f32*270.;b.y=72.+(n/4) as f32*195.;b.w=248.;b.h=168.;}self.changed()}
 if self.link.is_some(){ui.label("Choose another beat to toggle a link. Esc cancels.");}else{ui.label("Double-click to edit    •    Drag corners to resize    •    Right-click to link");}ui.set_min_width(ui.available_width());
 });});
        let z = self.board_zoom;
        let mut edit = None;
        let mut link = None;
        let mut scene = None;
        ScrollArea::both()
            .id_salt("board")
            .drag_to_scroll(false)
            .show_viewport(ui, |ui, vp| {
                let (w, h) = self.doc.beats.iter().fold((1700f32, 1100f32), |(w, h), b| {
                    (w.max(b.x + b.w + 200.), h.max(b.y + b.h + 200.))
                });
                let (r, _) = ui.allocate_exact_size(vec2(w, h) * z, Sense::hover());
                let mut canvas = ui.painter_at(r);
                if self.tour.is_some() {
                    canvas.set_fade_to_color(None);
                }
                canvas.rect_filled(
                    r,
                    0,
                    if self.dark {
                        rgb([32, 34, 39])
                    } else {
                        rgb([239, 240, 243])
                    },
                );
                let grid = if self.dark {
                    Color32::from_white_alpha(10)
                } else {
                    Color32::from_black_alpha(10)
                };
                let step = z * 20.;
                for i in (vp.left() / step) as i32..=(vp.right() / step) as i32 {
                    canvas.vline(r.left() + step * i as f32, r.y_range(), (0.65, grid));
                }
                for i in (vp.top() / step) as i32..=(vp.bottom() / step) as i32 {
                    canvas.hline(r.x_range(), r.top() + step * i as f32, (0.65, grid));
                }
                let label = Rect::from_min_size(r.min + vec2(28., 15.) * z, vec2(700., 37.) * z);
                canvas.rect_filled(label, 1, ui.visuals().panel_fill);
                canvas.text(
                    label.left_center() + vec2(12., 0.),
                    Align2::LEFT_CENTER,
                    "Major beats",
                    font("Semibold", 16. * z),
                    ui.visuals().strong_text_color(),
                );
                let rect =
                    |b: &Beat| Rect::from_min_size(r.min + vec2(b.x, b.y) * z, vec2(b.w, b.h) * z);
                for b in &self.doc.beats {
                    for &j in &b.links {
                        if let Some(end) = self.doc.beats.get(j) {
                            canvas.line_segment(
                                [rect(b).center(), rect(end).center()],
                                (
                                    2. * z,
                                    rgb(if b.rgb == [255; 3] {
                                        [141, 155, 185]
                                    } else {
                                        b.rgb
                                    }),
                                ),
                            );
                        }
                    }
                }
                for i in 0..self.doc.beats.len() {
                    let b = &self.doc.beats[i];
                    let area = rect(b);
                    let p = canvas.with_clip_rect(area.intersect(canvas.clip_rect()));
                    let res = ui
                        .interact(area, ui.id().with(("beat", i)), Sense::click_and_drag())
                        .on_hover_cursor(CursorIcon::Grab);
                    let grip = Rect::from_min_size(area.max - vec2(20., 20.), vec2(20., 20.));
                    let resize = ui
                        .interact(grip, ui.id().with(("resize", i)), Sense::drag())
                        .on_hover_cursor(CursorIcon::ResizeNwSe);
                    let dark = self.dark && b.rgb == [255; 3];
                    let ink = if dark {
                        Color32::WHITE
                    } else {
                        rgb([20, 27, 37])
                    };
                    canvas.rect_filled(
                        area.translate(vec2(1., 2.)),
                        2,
                        Color32::from_black_alpha(20),
                    );
                    p.rect_filled(area, 2, if dark { rgb([63, 66, 74]) } else { rgb(b.rgb) });
                    if self.link == Some(i) || res.hovered() {
                        p.rect_stroke(area, 2, (1.6, ACCENT), StrokeKind::Inside);
                    }
                    let pt = area.min + vec2(13., 8.) * z;
                    let act = b.h < 70.;
                    if b.first > 0 {
                        p.text(
                            area.right_top() + vec2(-11., 13.) * z,
                            Align2::RIGHT_TOP,
                            format!("Goal   {} – {}", b.first, b.last.max(b.first)),
                            font("UI", 11. * z),
                            ink,
                        );
                    }
                    textblock(
                        &p,
                        Rect::from_min_size(
                            pt,
                            vec2((b.w - if b.first > 0 { 96. } else { 20. }) * z, 29. * z),
                        ),
                        &b.title,
                        if act { 21. * z } else { 16. * z },
                        ink,
                        true,
                    );
                    if !act {
                        textblock(
                            &p,
                            Rect::from_min_max(
                                pt + vec2(0., 31.) * z,
                                area.max - vec2(12., 9.) * z,
                            ),
                            &b.body,
                            15. * z,
                            ink,
                            false,
                        );
                    }
                    for j in [5., 9., 13.] {
                        p.line_segment(
                            [area.max - vec2(j, 2.), area.max - vec2(2., j)],
                            (1., Color32::from_black_alpha(58)),
                        );
                    }
                    if res.clicked() && self.link.is_some() {
                        link = Some(i)
                    } else if res.double_clicked() {
                        edit = Some(i)
                    }
                    if res
                        .context_menu(|ui| {
                            for t in ["Edit", "Connect / disconnect", "Convert to scene"] {
                                if ui.button(t).clicked() {
                                    match t {
                                        "Edit" => edit = Some(i),
                                        "Convert to scene" => scene = Some(i),
                                        _ => self.link = Some(i),
                                    }
                                    ui.close_menu()
                                }
                            }
                        })
                        .is_some()
                    {
                        self.context = true;
                    }
                    if res.drag_started() || resize.drag_started() {
                        self.record(false)
                    }
                    if res.dragged() || resize.dragged() {
                        let b = &mut self.doc.beats[i];
                        if resize.dragged() {
                            let v = resize.drag_delta() / z;
                            b.w = (b.w + v.x).clamp(130., 1200.);
                            b.h = (b.h + v.y).clamp(36., 1200.);
                        } else {
                            let v = res.drag_delta() / z;
                            b.x = (b.x + v.x).clamp(0., 24000.);
                            b.y = (b.y + v.y).clamp(0., 12000.)
                        }
                        self.dirty = true;
                        self.saved.get_or_insert_with(Instant::now);
                    }
                }
            });
        if let Some(i) = edit {
            self.panel.beat = i;
            self.act("Edit beat")
        }
        if let Some(i) = link
            && let Some(j) = self.link.take()
            && i != j
        {
            self.record(false);
            let bs = &mut self.doc.beats;
            if bs[j].links.contains(&i) {
                bs[j].links.retain(|x| *x != i)
            } else if bs[i].links.contains(&j) {
                bs[i].links.retain(|x| *x != j)
            } else {
                bs[j].links.push(i)
            }
            self.changed()
        }
        if let Some(i) = scene {
            self.record(false);
            let b = self.remove_beat(i);
            let mut p = P::new(1, &b.title);
            p.summary = b.body;
            self.doc.paragraphs.push(p);
            self.jump(self.doc.paragraphs.len() - 1);
            self.changed()
        }
    }
    pub fn remove_beat(&mut self, i: usize) -> Beat {
        self.link = None;
        let b = self.doc.beats.remove(i);
        for x in &mut self.doc.beats {
            x.links.retain(|v| *v != i);
            for l in &mut x.links {
                if *l > i {
                    *l -= 1
                }
            }
        }
        b
    }
    pub fn report_text(&self) -> String {
        let mut s = format!(
            "{}    /    {}\n\n",
            self.doc.title.to_uppercase(),
            REPORTS[self.report].to_uppercase()
        );
        let l = &self.layout;
        let mut who = String::new();
        let mut places = std::collections::BTreeMap::<String, Vec<usize>>::new();
        match self.report {
            0 | 7 => {
                s += &format!(
                    "{} pages       {} scenes       {} words       {} speaking roles\n\n",
                    l.pages,
                    l.scenes.len(),
                    l.words,
                    l.cast.len()
                );
                for k in K {
                    let ps = self.doc.paragraphs.iter().filter(|p| p.kind == k);
                    let n = ps.clone().count();
                    if n > 0 {
                        s += &format!(
                            "{k:20}   {n:5} elements   {:6} words\n",
                            ps.map(|p| p.text.split_whitespace().count()).sum::<usize>()
                        )
                    }
                }
            }
            1 => {
                for (name, (_, c, w)) in &l.cast {
                    s += &format!("{name:24} {c:4} speeches     {w:6} words\n")
                }
            }
            _ => {
                let mut scene = String::new();
                let mut last = String::new();
                for (i, p) in self.doc.paragraphs.iter().enumerate() {
                    let page = l.page(i);
                    if p.k() == 1 {
                        scene = p.shown();
                        who.clear();
                        places
                            .entry(scene.split(" - ").next().unwrap().to_owned())
                            .or_default()
                            .push(page)
                    }
                    if p.k() == 3 {
                        who = p.name()
                    }
                    match self.report {
                        2 if who == self.role && p.k() == 5 => {
                            if last != scene {
                                s += &format!("\n{scene}\n");
                                last = scene.clone()
                            }
                            s += &format!("p.{page:<3}  {}   {}\n", who, p.text)
                        }
                        3 if p.k() == 1 => {
                            s += &format!("p.{page:<3}  {scene}\n       {}\n", p.summary)
                        }
                        5 => {
                            for t in p.notes() {
                                s += &format!("p.{page:<3}  {scene}\n       {t}\n\n")
                            }
                        }
                        6 if !p.tag.is_empty() => {
                            s += &format!("p.{page:<3}  {}    {}\n", p.tag, p.text)
                        }
                        _ => {}
                    }
                }
                if self.report == 4 {
                    for (place, pages) in places {
                        s += &format!("{place:30}   {} scenes   pp. {pages:?}\n", pages.len())
                    }
                }
            }
        }
        s
    }
    pub fn reports(&mut self, ui: &mut Ui) {
        Frame::NONE
            .fill(ui.visuals().panel_fill)
            .inner_margin(8)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (n, &t) in REPORTS.iter().enumerate() {
                        if ui.selectable_label(self.report == n, t).clicked() {
                            self.report = n
                        }
                    }
                    if self.report == 2 {
                        if !self.layout.cast.contains_key(&self.role) {
                            self.role = self.layout.cast.keys().next().cloned().unwrap_or_default()
                        }
                        ComboBox::from_id_salt("cast")
                            .selected_text(&self.role)
                            .show_ui(ui, |ui| {
                                for k in self.layout.cast.keys() {
                                    ui.selectable_value(&mut self.role, k.clone(), k);
                                }
                            });
                    }
                    if ui.button("Save text").clicked() {
                        self.save("txt", true);
                    }
                    if ui.button("Print").clicked() {
                        self.act("Print")
                    }
                });
                ui.set_min_width(ui.available_width());
            });
        let text = self.report_text();
        ScrollArea::vertical()
            .id_salt(("report", self.report))
            .show(ui, |ui| {
                ui.add_space(20.);
                ui.horizontal(|ui| {
                    ui.add_space(((ui.available_width() - 790.) / 2.).max(0.));
                    Frame::NONE
                        .fill(Color32::WHITE)
                        .inner_margin(56)
                        .show(ui, |ui| {
                            ui.set_min_size(vec2(678., 886.));
                            ui.set_max_width(678.);
                            ui.label(
                                RichText::new(text)
                                    .font(font("Page", 16.))
                                    .color(Color32::BLACK),
                            );
                        });
                });
            });
    }
}
