use crate::{files::Res, model::*};
use windows_sys::Win32::{
    Foundation::GlobalFree, Graphics::Gdi::*, Storage::Xps::*, UI::Controls::Dialogs::*,
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
struct Printer(PRINTDLGW);
impl Drop for Printer {
    fn drop(&mut self) {
        unsafe {
            if !self.0.hDC.is_null() {
                DeleteDC(self.0.hDC);
            }
            for h in [self.0.hDevMode, self.0.hDevNames] {
                if !h.is_null() {
                    GlobalFree(h);
                }
            }
        }
    }
}
pub type Page = Vec<(f32, f32, String, String)>;
pub fn expand(text: &str, d: &Doc, page: &str) -> String {
    text.replace("{page}", page)
        .replace("{title}", &d.title)
        .chars()
        .take(56)
        .collect()
}
fn cover_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for line in text.lines() {
        for (a, b) in wrap(line, 55) {
            lines.push(line.chars().skip(a).take(b - a).collect());
        }
    }
    lines
}

fn cover(d: &Doc) -> Vec<Page> {
    // Keep physical lines separate for both TextOutW and PDF text operators.
    let mut pages = vec![Page::new()];
    let mut y = 380.0_f32;
    let credit = if d.author.trim().is_empty() {
        ""
    } else {
        "Written by"
    };
    for (block, style, gap) in [
        (d.title.as_str(), "Bold", 34.),
        (credit, "", 19.),
        (&d.author, "", 0.),
        (&d.contact, "Contact", 0.),
    ] {
        let lines = cover_lines(block);
        if style == "Contact" {
            y = y.max(907. - 16. * lines.len() as f32);
        }
        for row in lines {
            if y > 944. {
                pages.push(Page::new());
                y = 96.;
            }
            let (x, format) = if style == "Contact" {
                (144., String::new())
            } else {
                let width = crate::shaping::offsets(&row).last().copied().unwrap_or(0.);
                (408. - width * 0.5, style.to_string())
            };
            pages.last_mut().unwrap().push((x, y, row, format));
            y += 16.;
        }
        y += gap;
    }
    pages
}
pub fn pages(d: &Doc, l: &Layout, report: Option<String>) -> Vec<Page> {
    let mut pages: Vec<Vec<(f32, f32, String, String)>> = vec![];
    if let Some(text) = report {
        let mut lines = vec![];
        for line in text.lines() {
            for (a, b) in wrap(line, 69) {
                lines.push(line.chars().skip(a).take(b - a).collect::<String>())
            }
        }
        for chunk in lines.chunks(54) {
            pages.push(
                chunk
                    .iter()
                    .enumerate()
                    .map(|(n, t)| (96., 96. + n as f32 * 16., t.clone(), String::new()))
                    .collect(),
            )
        }
    } else {
        if d.cover {
            pages.extend(cover(d));
        }
        let off = pages.len();
        pages.resize(off + l.pages, vec![]);
        for n in 0..l.pages {
            let page = &mut pages[n + off];
            if !d.watermark.is_empty() {
                let text = expand(&d.watermark, d, &l.labels[n]);
                page.push((
                    (408. - 4.8 * text.chars().count() as f32).max(100.),
                    518.,
                    text,
                    "Watermark".into(),
                ));
            }
            for (t, y) in [(&d.header, 48.), (&d.footer, 987.)] {
                if !t.is_empty() {
                    page.push((144., y, expand(t, d, &l.labels[n]), String::new()));
                }
            }
        }
        for n in 1..l.pages {
            pages[n + off].push((718., 48., format!("{}.", l.labels[n]), String::new()));
        }
        for (pg, y, text) in &l.markers {
            pages[off + pg].push((336., *y, text.clone(), String::new()));
        }
        let mut scene = 0;
        for line in &l.lines {
            let p = &d.paragraphs[line.i];
            let page = &mut pages[off + line.page];
            if line.a == 0 && p.k() == 1 && d.numbers {
                scene += 1;
                let num = if p.scene_number.is_empty() {
                    scene.to_string()
                } else {
                    p.scene_number.clone()
                };
                for x in [97., 742.] {
                    page.push((x, line.y, num.clone(), String::new()));
                }
            }
            if let Some(set) = d
                .sets
                .iter()
                .find(|s| s.name == p.revision && (!d.active_only || p.revision == d.active_set))
            {
                page.push((759., line.y, set.mark.clone(), String::new()));
            }
            let stops = crate::shaping::offsets(&p.part(line.a, line.b));
            let mut a = line.a;
            while a < line.b {
                let b = p
                    .runs
                    .iter()
                    .find(|r| r.0 > a)
                    .map_or(line.b, |r| r.0.min(line.b));
                let mut t = p.shown().chars().skip(a).take(b - a).collect::<String>();
                if b == line.b {
                    t += &line.label
                }
                page.push((
                    line.x + stops[a - line.a],
                    line.y,
                    t,
                    if d.highlighted(line.i) {
                        format!("{}+Highlight", p.fmt(a))
                    } else {
                        p.fmt(a).into()
                    },
                ));
                a = b;
            }
        }
    }
    pages
}
pub fn send(d: &Doc, l: &Layout, report: Option<String>) -> Res<()> {
    let pages = pages(d, l, report);
    // The dialog owns its device mode handles until the job is finished.
    unsafe {
        let mut dlg = Printer(std::mem::zeroed());
        dlg.0.lStructSize = std::mem::size_of::<PRINTDLGW>() as u32;
        dlg.0.Flags = PD_RETURNDC | PD_NOSELECTION | PD_USEDEVMODECOPIESANDCOLLATE;
        dlg.0.nCopies = 1;
        dlg.0.nMinPage = 1;
        dlg.0.nMaxPage = pages.len().min(65535) as u16;
        dlg.0.nFromPage = 1;
        dlg.0.nToPage = dlg.0.nMaxPage;
        if PrintDlgW(&mut dlg.0) == 0 {
            return if CommDlgExtendedError() == 0 {
                Ok(())
            } else {
                Err("Unable to open the print dialog".into())
            };
        }
        let dc = dlg.0.hDC;
        let title = wide(&d.title);
        let mut info: DOCINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of_val(&info) as i32;
        info.lpszDocName = title.as_ptr();
        let dx = GetDeviceCaps(dc, LOGPIXELSX as i32) as f32 / 96.;
        let dy = GetDeviceCaps(dc, LOGPIXELSY as i32) as f32 / 96.;
        let left = GetDeviceCaps(dc, PHYSICALOFFSETX as i32);
        let top = GetDeviceCaps(dc, PHYSICALOFFSETY as i32);
        if StartDocW(dc, &info) <= 0 {
            return Err("Printing cancelled or unavailable".into());
        }
        for (n, page) in pages.iter().enumerate() {
            if dlg.0.Flags & PD_PAGENUMS != 0
                && !(dlg.0.nFromPage as usize..=dlg.0.nToPage as usize).contains(&(n + 1))
            {
                continue;
            }
            if StartPage(dc) <= 0 {
                AbortDoc(dc);
                return Err("Cannot start page".into());
            }
            for (x, y, t, s) in page {
                if t.is_empty() {
                    continue;
                }
                SetTextColor(dc, if s == "Watermark" { 0xcccccc } else { 0 });
                SetBkMode(
                    dc,
                    if s.contains("Highlight") {
                        OPAQUE
                    } else {
                        TRANSPARENT
                    } as i32,
                );
                SetBkColor(dc, 0x92ecff);
                let face = CreateFontW(
                    -(16. * dy).round() as i32,
                    0,
                    0,
                    0,
                    if s.contains("Bold") { 700 } else { 400 },
                    s.contains("Italic") as u32,
                    s.contains("Underline") as u32,
                    s.contains("Strikeout") as u32,
                    1,
                    0,
                    0,
                    0,
                    0,
                    wide(if crate::shaping::complex(t) {
                        "Nirmala UI"
                    } else {
                        "Courier New"
                    })
                    .as_ptr(),
                );
                let prev = SelectObject(dc, face);
                let txt = wide(t);
                let ok = TextOutW(
                    dc,
                    (x * dx).round() as i32 - left,
                    (y * dy).round() as i32 - top,
                    txt.as_ptr(),
                    (txt.len() - 1) as i32,
                );
                SelectObject(dc, prev);
                DeleteObject(face);
                if ok == 0 {
                    AbortDoc(dc);
                    return Err("Print output failed".into());
                }
            }
            if EndPage(dc) <= 0 {
                AbortDoc(dc);
                return Err("Printing cancelled".into());
            }
        }
        if EndDoc(dc) <= 0 {
            return Err("Could not finish print job".into());
        }
    }
    Ok(())
}
