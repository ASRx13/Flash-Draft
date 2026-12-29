use crate::model::*;
use roxmltree::Node;
use std::{fs, io::Write, path::Path};
pub type Res<T> = Result<T, Box<dyn std::error::Error>>;
pub fn ext(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
pub fn write(path: &Path, data: &[u8]) -> Res<()> {
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut f = tempfile::NamedTempFile::new_in(dir)?;
    f.write_all(data)?;
    f.as_file().sync_all()?;
    f.persist(path)?;
    Ok(())
}
pub fn load(path: &Path) -> Res<Doc> {
    if fs::metadata(path)?.len() > 64 * 1024 * 1024 {
        return Err("This document exceeds 64 MiB.".into());
    }
    let bytes = fs::read(path)?;
    let mut d = if bytes.starts_with(b"%PDF") {
        let pdf = lopdf::Document::load_mem(&bytes)?;
        let text = pdf.extract_text(&pdf.get_pages().into_keys().collect::<Vec<_>>())?;
        if text.trim().is_empty() {
            return Err("No selectable text. Scans require OCR.".into());
        }
        plain(&text)
    } else {
        let s = if bytes.starts_with(&[255, 254]) || bytes.starts_with(&[254, 255]) {
            let le = bytes[0] == 255;
            String::from_utf16(
                &bytes[2..]
                    .chunks_exact(2)
                    .map(|b| {
                        if le {
                            u16::from_le_bytes([b[0], b[1]])
                        } else {
                            u16::from_be_bytes([b[0], b[1]])
                        }
                    })
                    .collect::<Vec<_>>(),
            )?
        } else {
            String::from_utf8(bytes)?
        };
        let s = s.trim_start_matches('\u{feff}');
        match ext(path).as_str() {
            "flash" => serde_json::from_str(s)?,
            "fdx" | "fdxt" => fdx(s)?,
            "fountain" | "txt" => plain(s),
            _ => return Err("Choose a .flash, FDX, FDXT, PDF, Fountain or text document.".into()),
        }
    };
    if d.paragraphs.is_empty() {
        d.paragraphs.push(P::new(1, ""))
    }
    if d.elements.len() != K.len()
        || d.elements.iter().any(|e| {
            e.next >= K.len()
                || e.before > 6
                || !(0.0..=7.5).contains(&e.left)
                || e.right <= e.left
                || e.right > 8.5
        })
    {
        d.elements = defaults()
    }
    if d.title.trim().is_empty() || d.title == "Untitled" && ext(path) != "flash" {
        d.title = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
    if d.sets.is_empty() {
        d.sets = Doc::default().sets
    }
    if !d.sets.iter().any(|s| s.name == d.active_set) {
        d.active_set = d.sets[0].name.clone()
    }
    for p in &mut d.paragraphs {
        p.text = p.text.replace(['\n', '\r', '\t'], " ");
    }
    let len = d.beats.len();
    for b in &mut d.beats {
        b.w = b.w.clamp(130., 1200.);
        b.h = b.h.clamp(36., 1200.);
        b.x = b.x.clamp(0., 24000.);
        b.y = b.y.clamp(0., 12000.);
        b.links.retain(|i| *i < len)
    }
    Ok(d)
}
fn txt(p: Node) -> String {
    p.children()
        .filter(Node::is_element)
        .map(|n| match n.tag_name().name() {
            "Text" => n.text().unwrap_or_default(),
            "Tab" => "    ",
            "LineBreak" => " ",
            _ => "",
        })
        .collect()
}
fn num(n: Node, k: &str) -> usize {
    n.attribute(k).and_then(|s| s.parse().ok()).unwrap_or(0)
}
fn color(s: Option<&str>) -> [u8; 3] {
    let s = s.unwrap_or("").trim_start_matches('#');
    let w = s.len() / 3;
    [0, 1, 2].map(|i| {
        s.get(w * i..w * i + 2)
            .and_then(|s| u8::from_str_radix(s, 16).ok())
            .unwrap_or(255)
    })
}
fn hex(c: [u8; 3]) -> String {
    format!(
        "#{:04X}{:04X}{:04X}",
        c[0] as usize * 257,
        c[1] as usize * 257,
        c[2] as usize * 257
    )
}
fn fdx(s: &str) -> Res<Doc> {
    let xml = roxmltree::Document::parse(s)?;
    let root = xml.root_element();
    let content = root
        .children()
        .find(|n| n.has_tag_name("Content"))
        .ok_or("Missing screenplay content")?;
    let mut d = Doc::default();
    d.paragraphs.clear();
    let mut ids = std::collections::HashMap::new();
    if let Some(r) = root.children().find(|n| n.has_tag_name("Revisions")) {
        let sets: Vec<_> = r
            .children()
            .filter(|n| n.has_tag_name("Revision"))
            .map(|n| {
                let name = n.attribute("Name").unwrap_or("Revision");
                ids.insert(n.attribute("ID").unwrap_or(""), name);
                Set {
                    name: name.into(),
                    mark: n.attribute("Mark").unwrap_or("*").into(),
                    color: color(n.attribute("PageColor")),
                }
            })
            .collect();
        if !sets.is_empty() {
            d.active_set = ids
                .get(r.attribute("ActiveSet").unwrap_or("1"))
                .copied()
                .unwrap_or(&sets[0].name)
                .into();
            d.sets = sets;
            d.show_colors = r.attribute("ShowPageColor") == Some("Yes");
            d.tracking = r.attribute("RevisionMode") == Some("Yes");
            d.active_only = r.attribute("RevisionsShown") == Some("Active");
        }
    }
    for n in content.descendants().filter(|n| {
        n.has_tag_name("Paragraph")
            && !n.children().any(|c| c.has_tag_name("DualDialogue"))
            && !n.ancestors().any(|a| a.has_tag_name("ScriptNote"))
    }) {
        let mut p = P {
            kind: n.attribute("Type").unwrap_or("General").into(),
            text: txt(n),
            scene_number: n.attribute("Number").unwrap_or_default().into(),
            ..Default::default()
        };
        if p.k() == 1 && !p.scene_number.is_empty() {
            d.numbers = true;
        }
        p.dual = p.k() == 3
            && n.parent().is_some_and(|a| a.has_tag_name("DualDialogue"))
            && n.prev_siblings()
                .skip(1)
                .any(|a| a.attribute("Type") == Some("Character"));
        let mut offset = 0;
        for t in n.children().filter(Node::is_element) {
            if t.has_tag_name("SceneProperties") {
                p.summary = t.attribute("Title").unwrap_or_default().into();
            }
            if t.has_tag_name("Text") {
                if let Some(name) = t.attribute("RevisionID").and_then(|id| ids.get(id)) {
                    p.revision = name.to_string();
                }
                let style = t.attribute("Style").unwrap_or_default();
                if offset == 0 {
                    p.style = style.into()
                } else if p.fmt(offset) != style {
                    p.runs.push((offset, style.into()));
                }
                offset += t.text().unwrap_or_default().chars().count();
            } else if t.has_tag_name("Tab") {
                offset += 4
            } else if t.has_tag_name("LineBreak") {
                offset += 1
            }
        }
        d.paragraphs.push(p);
    }
    if let Some(t) = root.children().find(|n| n.has_tag_name("TitlePage")) {
        for p in t.descendants().filter(|n| n.has_tag_name("Paragraph")) {
            let v = txt(p);
            let v = v.trim();
            if v.is_empty() || matches!(v.to_lowercase().as_str(), "written by" | "by") {
                continue;
            }
            if p.attribute("Alignment") == Some("Center") {
                if !d.cover {
                    d.title = v.into();
                    d.cover = true
                } else if d.author.is_empty() {
                    d.author = v.into()
                }
            } else {
                if !d.contact.is_empty() {
                    d.contact.push('\n')
                }
                d.contact += v
            }
        }
    }
    let mut start = 0;
    let ends: Vec<_> = d
        .paragraphs
        .iter()
        .map(|p| {
            start += p.text.encode_utf16().count() + 1;
            start
        })
        .collect();
    for n in root.descendants().filter(|n| n.has_tag_name("ScriptNote")) {
        let off = n
            .attribute("Range")
            .unwrap_or("0")
            .split(',')
            .next()
            .unwrap()
            .parse()
            .unwrap_or(0);
        let i = ends.partition_point(|v| *v <= off);
        if let Some(p) = d.paragraphs.get_mut(i) {
            let content = n
                .descendants()
                .filter(|n| n.has_tag_name("Paragraph"))
                .map(txt)
                .collect::<Vec<_>>()
                .join("\n");
            if p.note.is_empty() {
                p.note = content
            } else {
                p.extra_notes.push(content)
            }
        }
    }
    let mut beats = std::collections::HashMap::new();
    for n in root
        .descendants()
        .filter(|n| n.has_tag_name("ListItem") && n.attribute("Type") == Some("Beat"))
    {
        let mut b = Beat {
            title: n.attribute("Title").unwrap_or_default().into(),
            rgb: color(n.attribute("Color")),
            body: n
                .descendants()
                .filter(|n| n.has_tag_name("Paragraph"))
                .map(txt)
                .collect::<Vec<_>>()
                .join("\n"),
            ..Default::default()
        };
        if let Some(g) = n
            .descendants()
            .find(|a| a.attribute("Type") == Some("PageGoal"))
        {
            b.first = num(g, "Number").saturating_add(1);
            b.last = b.first.saturating_add(num(g, "Length").saturating_sub(1))
        }
        beats.insert(n.attribute("Id").unwrap_or_default(), d.beats.len());
        d.beats.push(b);
    }
    for n in root.descendants().filter(Node::is_element) {
        if n.has_tag_name("Item")
            && let Some(&i) = n.attribute("Id").and_then(|k| beats.get(k))
        {
            let b = &mut d.beats[i];
            b.x = num(n, "Left") as f32;
            b.y = num(n, "Top") as f32;
            b.w = num(n, "Width") as f32;
            b.h = num(n, "Height") as f32;
        }
        if n.attribute("Type") == Some("PeerLink")
            && let (Some(&i), Some(&j)) = (
                n.attribute("StartPoint").and_then(|k| beats.get(k)),
                n.attribute("EndPoint").and_then(|k| beats.get(k)),
            )
        {
            d.beats[i].links.push(j);
        }
    }
    Ok(d)
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn yes(v: bool) -> &'static str {
    if v { "Yes" } else { "No" }
}
pub fn xml(d: &Doc) -> String {
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><FinalDraft DocumentType="Script" Template="No" Version="5"><Content>"#,
    );
    let mut scene = 0;
    let mut group = false;
    let mut pos = 0;
    let mut notes = String::new();
    let mut note_id = 0;
    for (i, p) in d.paragraphs.iter().enumerate() {
        if group && !matches!(p.k(), 4 | 5) && !p.dual {
            s += "</DualDialogue></Paragraph>";
            group = false;
        }
        if p.k() == 3
            && !group
            && !p.dual
            && d.paragraphs[i + 1..]
                .iter()
                .find(|q| !matches!(q.k(), 4 | 5))
                .is_some_and(|q| q.k() == 3 && q.dual)
        {
            s += "<Paragraph><DualDialogue>";
            group = true;
        }
        let mut number = String::new();
        if p.k() == 1 {
            scene += 1;
            if d.numbers {
                number = format!(
                    " Number=\"{}\"",
                    if p.scene_number.is_empty() {
                        scene.to_string()
                    } else {
                        esc(&p.scene_number)
                    }
                )
            }
        }
        s += &format!("<Paragraph Type=\"{}\"{number}>", esc(&p.kind));
        let rev = d
            .sets
            .iter()
            .position(|r| r.name == p.revision)
            .map(|j| format!(" RevisionID=\"{}\"", j + 1))
            .unwrap_or_default();
        let mut start = 0;
        for end in p.runs.iter().map(|r| r.0).chain([p.len()]) {
            let end = end.min(p.len());
            if end >= start {
                s += &format!(
                    "<Text Style=\"{}\"{rev}>{}</Text>",
                    esc(p.fmt(start)),
                    esc(&p.part(start, end))
                );
                start = end;
            }
        }
        if !p.summary.is_empty() {
            s += &format!("<SceneProperties Title=\"{}\"/>", esc(&p.summary))
        }
        s += "</Paragraph>";
        let end = pos + p.text.encode_utf16().count();
        for note in p.notes() {
            note_id += 1;
            notes += &format!(
                r#"<ScriptNote Id="{note_id}" Range="{pos},{end}" Type="General"><Paragraph><Text>{}</Text></Paragraph></ScriptNote>"#,
                esc(note)
            )
        }
        pos = end + 1;
    }
    if group {
        s += "</DualDialogue></Paragraph>"
    }
    s += "</Content>";
    if d.cover {
        s += "<TitlePage><Content>";
        for t in [&d.title, "Written by", &d.author] {
            s += &format!(
                "<Paragraph Alignment=\"Center\"><Text>{}</Text></Paragraph>",
                esc(t)
            )
        }
        s += &format!(
            "<Paragraph><Text>{}</Text></Paragraph></Content></TitlePage>",
            esc(&d.contact)
        )
    }
    let active = d
        .sets
        .iter()
        .position(|r| r.name == d.active_set)
        .unwrap_or(0)
        + 1;
    s += &format!(
        r#"<Revisions ActiveSet="{active}" RevisionMode="{}" ShowPageColor="{}" RevisionsShown="{}">"#,
        yes(d.tracking),
        yes(d.show_colors),
        if d.active_only { "Active" } else { "All" }
    );
    for (j, r) in d.sets.iter().enumerate() {
        s += &format!(
            r#"<Revision ID="{}" Name="{}" Mark="{}" PageColor="{}"/>"#,
            j + 1,
            esc(&r.name),
            esc(&r.mark),
            hex(r.color)
        )
    }
    s += "</Revisions><ListItems>";
    let mut board = String::new();
    let id = |i: usize| format!("654aac69-132a-440b-b95f-{i:012x}");
    let mut next = d.beats.len();
    for (i, b) in d.beats.iter().enumerate() {
        s += &format!(
            r#"<ListItem Type="Beat" Id="{}" Color="{}" Title="{}">"#,
            id(i),
            hex(b.rgb),
            esc(&b.title)
        );
        if b.first > 0 {
            s += &format!(
                r#"<SubordinateTo Type="PageGoal" Number="{}" Length="{}" Level="Outline 1"/>"#,
                b.first - 1,
                b.last.saturating_sub(b.first).saturating_add(1)
            )
        }
        s += "<Content>";
        for t in b.body.lines() {
            s += &format!("<Paragraph><Text>{}</Text></Paragraph>", esc(t))
        }
        s += "</Content></ListItem>";
        board += &format!(
            r#"<Item Id="{}" Left="{:.0}" Top="{:.0}" Width="{:.0}" Height="{:.0}"/>"#,
            id(i),
            b.x,
            b.y,
            b.w,
            b.h
        );
        for j in &b.links {
            s += &format!(
                r#"<ListItem Type="PeerLink" Id="{}" StartPoint="{}" EndPoint="{}" EndCap="Arrow"/>"#,
                id(next),
                id(i),
                id(*j)
            );
            board += &format!(
                r#"<Item Id="{}" Left="0" Top="0" Width="100" Height="100"/>"#,
                id(next)
            );
            next += 1;
        }
    }
    s += &format!(
        r#"</ListItems><DisplayBoards><DisplayBoard Type="Beat" Width="24000" Height="10000" Id="a02d64b1-309d-40b9-8fa3-27029d0a4436">{board}</DisplayBoard></DisplayBoards><ScriptNotes>{notes}</ScriptNotes></FinalDraft>"#
    );
    s
}
fn plain(text: &str) -> Doc {
    let mut d = Doc::default();
    d.paragraphs.clear();
    let mut speech = false;
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            speech = false;
            continue;
        }
        if d.paragraphs.is_empty() && t.starts_with("Title:") {
            d.title = t[6..].trim().into();
            d.cover = true;
            continue;
        }
        if d.paragraphs.is_empty() && t.starts_with("Author:") {
            d.author = t[7..].trim().into();
            continue;
        }
        let (k, s) = match t.as_bytes()[0] {
            b'.' => (1, &t[1..]),
            b'@' => (3, &t[1..]),
            b'!' => (2, &t[1..]),
            b'>' => (6, t[1..].trim()),
            b'#' => (
                11 + t.bytes().take_while(|c| *c == b'#').count().min(4),
                t.trim_start_matches('#').trim(),
            ),
            _ if heading(t) => (1, t),
            _ if t.ends_with("TO:") => (6, t),
            _ if t.starts_with('(') => (4, t),
            _ if speech => (5, t),
            _ if t.chars().any(char::is_uppercase) && t == t.to_uppercase() && t.len() < 42 => {
                (3, t)
            }
            _ => (2, t),
        };
        speech = matches!(k, 3..=5);
        d.paragraphs.push(P::new(k, s));
    }
    d
}
pub fn fountain(d: &Doc) -> String {
    let mut s = String::new();
    if d.cover {
        s += &format!("Title: {}\nAuthor: {}\n\n", d.title, d.author)
    }
    for p in &d.paragraphs {
        if !matches!(p.k(), 4 | 5) {
            s.push('\n')
        }
        s += match p.k() {
            1 => ".",
            3 => "@",
            6 => "> ",
            4 | 5 => "",
            12 => "# ",
            13 => "## ",
            14 => "### ",
            15 => "#### ",
            _ => "!",
        };
        s += &p.shown();
        s.push('\n')
    }
    s
}
