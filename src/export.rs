use super::*;
use lopdf::{Document, Stream, dictionary};
use std::fmt::Write;
fn ansi(t: &str) -> Option<Vec<u8>> {
    t.chars()
        .map(|c| match c {
            '‘' => Some(145),
            '’' => Some(146),
            '“' => Some(147),
            '”' => Some(148),
            '—' => Some(151),
            '–' => Some(150),
            '…' => Some(133),
            '•' => Some(149),
            '€' => Some(128),
            c => u8::try_from(c as u32).ok(),
        })
        .collect()
}
fn stream(page: &print::Page) -> Res<Vec<u8>> {
    let mut s = String::new();
    for (left, top, t, style) in page {
        if t.is_empty() {
            continue;
        }
        let x = left * 0.75;
        let y = 792. - top * 0.75;
        let w = shaping::offsets(t).last().copied().unwrap_or(0.) * 0.75;
        s += "q\n";
        if style.contains("Highlight") {
            writeln!(s, "1 .93 .56 rg {x} {} {w} 12 re f 0 g", y - 12.)?
        }
        if style == "Watermark" {
            s += ".8 g\n"
        }
        if let Some(text) = ansi(t) {
            let face = match (style.contains("Bold"), style.contains("Italic")) {
                (true, true) => 4,
                (true, false) => 2,
                (false, true) => 3,
                _ => 1,
            };
            write!(s, "BT /F{face} 12 Tf {x} {} Td <", y - 9.5)?;
            for b in text {
                write!(s, "{b:02X}")?
            }
            s += "> Tj ET\n";
        } else {
            // Store the original Unicode alongside vector outlines. Do not redistribute system font files.
            let face = shaping::face().ok_or("Install Nirmala UI to export this language.")?;
            let run = shaping::shape(t).ok_or("Unable to shape this line.")?;
            s += "/Span << /ActualText <FEFF";
            for unit in t.encode_utf16() {
                write!(s, "{unit:04X}")?
            }
            s += "> >> BDC\n";
            for g in run.glyphs {
                if g.id == 0 {
                    return Err(format!(
                        "Missing a glyph in PDF line “{}”. Try Windows Print instead.",
                        t.chars().take(32).collect::<String>()
                    )
                    .into());
                }
                let mut pen =
                    shaping::Outline::new(x + g.x * 0.75, y - g.y * 0.75, run.scale * 0.75);
                if face
                    .outline_glyph(rustybuzz::ttf_parser::GlyphId(g.id), &mut pen)
                    .is_some()
                {
                    s += &pen.commands;
                    s += "f\n";
                }
            }
            s += "EMC\n";
        }
        for (fmt, offset) in [("Underline", 11.), ("Strikeout", 6.)] {
            if style.contains(fmt) {
                writeln!(s, "0.6 w {x} {} m {} {} l S", y - offset, x + w, y - offset)?
            }
        }
        s += "Q\n";
    }
    Ok(s.into_bytes())
}
pub fn pdf(d: &Doc, l: &Layout) -> Res<Vec<u8>> {
    let mut pdf = Document::with_version("1.6");
    let pages = pdf.new_object_id();
    let mut fonts = lopdf::Dictionary::new();
    for (i, name) in [
        "Courier",
        "Courier-Bold",
        "Courier-Oblique",
        "Courier-BoldOblique",
    ]
    .iter()
    .enumerate()
    {
        let f=pdf.add_object(dictionary!{"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>*name,"Encoding"=>"WinAnsiEncoding"});
        fonts.set(format!("F{}", i + 1), f);
    }
    let res = pdf.add_object(dictionary! {"Font"=>fonts});
    let mut kids = vec![];
    for page in print::pages(d, l, None) {
        let content = pdf.add_object(Stream::new(dictionary! {}, stream(&page)?));
        let id = pdf.add_object(
            dictionary! {"Type"=>"Page","Parent"=>pages,"Contents"=>content,"Resources"=>res},
        );
        kids.push(id.into());
    }
    let count = kids.len() as i64;
    pdf.objects.insert(pages,dictionary!{"Type"=>"Pages","Kids"=>kids,"Count"=>count,"MediaBox"=>vec![0.into(),0.into(),612.into(),792.into()]}.into());
    let catalog = pdf.add_object(dictionary! {"Type"=>"Catalog","Pages"=>pages});
    pdf.trailer.set("Root", catalog);
    pdf.compress();
    let mut bytes = vec![];
    pdf.save_to(&mut bytes)?;
    Ok(bytes)
}
impl Studio {
    pub fn export_bytes(&self, fmt: &str) -> Res<Vec<u8>> {
        Ok(match fmt {
            "pdf" => pdf(&self.doc, &self.layout)?,
            "fdxt" => files::xml(&self.doc)
                .replacen("Template=\"No\"", "Template=\"Yes\"", 1)
                .into_bytes(),
            "fdx" => files::xml(&self.doc).into_bytes(),
            "txt" if self.view == View::Reports => self.report_text().into_bytes(),
            "txt" => self
                .doc
                .paragraphs
                .iter()
                .map(P::shown)
                .collect::<Vec<_>>()
                .join("\r\n\r\n")
                .into_bytes(),
            "fountain" => files::fountain(&self.doc).into_bytes(),
            _ => return Err("Unknown export format".into()),
        })
    }
    pub fn print_preview(&mut self, ctx: &Context) {
        let pages = self
            .preview_cache
            .take()
            .unwrap_or_else(|| print::pages(&self.doc, &self.layout, None));
        let count = pages.len();
        self.preview_page = self.preview_page.min(count - 1);
        TopBottomPanel::top("preview bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.set_height(43.);
                if ui.button("←  Back").clicked() || ctx.input(|i| i.key_pressed(Key::Escape)) {
                    self.proof = false
                }
                ui.separator();
                ui.label(bold("Print preview"));
                if ui.button("Previous").clicked() {
                    self.preview_page = self.preview_page.saturating_sub(1)
                }
                ui.label(format!("{} / {count}", self.preview_page + 1));
                if ui.button("Next").clicked() {
                    self.preview_page = (self.preview_page + 1).min(count - 1)
                }
                if ui.button("Page Setup").clicked() {
                    self.act("Page Setup")
                }
                if ui.button("Print…").clicked()
                    && let Err(e) = print::send(&self.doc, &self.layout, None)
                {
                    self.notice = e.to_string()
                }
                if welcome::button(ui, "Export PDF", 118.).clicked() {
                    self.save("pdf", true);
                }
            });
            if !self.notice.is_empty() {
                ui.label(&self.notice);
            }
        });
        CentralPanel::default()
            .frame(Frame::NONE.fill(rgb([68, 73, 84])))
            .show(ctx, |ui| {
                let z = ((ui.available_height() - 30.) / 1056.)
                    .min((ui.available_width() - 20.) / 816.);
                let r = Rect::from_center_size(ui.max_rect().center(), vec2(816., 1056.) * z);
                let p = ui.painter_at(r);
                p.rect_filled(r, 0, Color32::WHITE);
                for (x, y, t, s) in &pages[self.preview_page] {
                    let pos = r.min + vec2(*x, *y) * z;
                    let w = shaping::offsets(t).last().copied().unwrap_or(0.) * z;
                    if s.contains("Highlight") {
                        p.rect_filled(
                            Rect::from_min_size(pos, vec2(w, 16. * z)),
                            0,
                            rgb([255, 236, 137]),
                        );
                    }
                    let name = match (s.contains("Bold"), s.contains("Italic")) {
                        (true, true) => "BoldItalic",
                        (true, false) => "Bold",
                        (false, true) => "Italic",
                        _ => "Page",
                    };
                    shaping::paint(
                        &p,
                        pos,
                        t,
                        font(name, 16. * z),
                        if s == "Watermark" {
                            Color32::LIGHT_GRAY
                        } else {
                            Color32::BLACK
                        },
                        z,
                    );
                    for (key, h) in [("Underline", 15.), ("Strikeout", 8.)] {
                        if s.contains(key) {
                            p.line_segment(
                                [pos + vec2(0., h * z), pos + vec2(w, h * z)],
                                (0.75, Color32::BLACK),
                            );
                        }
                    }
                }
            });
        if self.proof {
            self.preview_cache = Some(pages);
        }
    }
}
