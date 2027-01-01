use super::*;
use files::*;
#[test]
fn template_exchange() {
    let dir = tempfile::tempdir().unwrap();
    for (file, cards, links, notes) in [("short.fdxt", 4, 2, 0), ("episode.fdxt", 12, 3, 12)] {
        // Independent synthetic input exercises the importer without private templates.
        let mut xml = String::from(
            r#"<FinalDraft Template="Yes"><Content><Paragraph Type="Scene Heading"><Text>INT. LOFT - DAY</Text></Paragraph></Content><ListItems>"#,
        );
        for i in 0..cards {
            xml += &format!(r#"<ListItem Type="Beat" Id="beat{i}" Title="Idea {i}"/>"#);
        }
        for i in 1..=links {
            xml += &format!(r#"<ListItem Type="PeerLink" StartPoint="beat0" EndPoint="beat{i}"/>"#);
        }
        xml += "</ListItems>";
        for i in 0..notes {
            xml += &format!(
                r#"<ScriptNote Range="0,1"><Paragraph><Text>Note {i}</Text></Paragraph></ScriptNote>"#
            );
        }
        xml += "</FinalDraft>";
        let path = dir.path().join(file);
        write(&path, xml.as_bytes()).unwrap();
        let doc = load(&path).unwrap();
        let l = layout(&doc);
        println!(
            "{file}: {} pages, {} scenes, {} paragraphs",
            l.pages,
            l.scenes.len(),
            doc.paragraphs.len()
        );
        assert_eq!(doc.beats.len(), cards);
        assert_eq!(
            doc.beats.iter().map(|b| b.links.len()).sum::<usize>(),
            links
        );
        let count = doc.paragraphs.iter().flat_map(P::notes).count();
        assert_eq!(count, notes);

        let again = roundtrip(&doc);
        assert_eq!(again.beats[0].links, (1..=links).collect::<Vec<_>>());
        assert_eq!(again.beats.len(), cards);
        assert_eq!(again.paragraphs.len(), doc.paragraphs.len());
        for (p, q) in doc.paragraphs.iter().zip(again.paragraphs.iter()) {
            assert_eq!(
                (&p.text, &p.kind, &p.note, &p.extra_notes),
                (&q.text, &q.kind, &q.note, &q.extra_notes)
            )
        }
    }
}
fn roundtrip(doc: &Doc) -> Doc {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("test.fdx");
    write(&f, xml(doc).as_bytes()).unwrap();
    load(&f).unwrap()
}
#[test]
fn mixed_styles_and_unicode() {
    let mut d = Doc::default();
    let mut p = P::new(2, "One 🎬 three");
    p.format(4, 5, "Italic", true);
    d.paragraphs = vec![p];
    assert_eq!(roundtrip(&d).paragraphs, d.paragraphs);
    let at = d.replace((0, 4), (0, 5), "two", false);
    assert_eq!(at, (0, 7));
    assert_eq!(d.paragraphs[0].fmt(5), "Italic");
    d.replace(at, at, "\n", true);
    assert_eq!(d.paragraphs[1].text, " three");
    assert_eq!(d.paragraphs[1].fmt(0), "");
}
#[test]
fn dual_dialogue() {
    let mut d = Doc::default();
    d.paragraphs = vec![
        P::new(3, "IAN"),
        P::new(5, "One."),
        P::new(3, "JAN"),
        P::new(5, "Two."),
        P::new(2, "Silence."),
    ];
    d.paragraphs[2].dual = true;
    let l = layout(&d);
    assert_eq!(l.lines[0].y, l.lines[2].y);
    assert!(l.lines[1].x < l.lines[3].x);
    assert_eq!(roundtrip(&d).paragraphs, d.paragraphs)
}
#[test]
fn scene_move() {
    let mut d = Doc::sample();
    let old = layout(&d);
    let to = d.reorder(&old.scenes, 0, 3);
    assert!(!d.paragraphs[to + 1].note.is_empty());
    assert_eq!(layout(&d).words, old.words)
}
#[test]
fn native_project() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("backup.flash");
    let mut d = Doc::sample();
    d.paragraphs[0].tag = "Weather".into();
    d.paragraphs[1].alternatives.push("A".into());
    d.tracking = true;
    d.mark(1);
    write(&path, &serde_json::to_vec(&d).unwrap()).unwrap();
    let other = load(&path).unwrap();
    assert_eq!(d.paragraphs, other.paragraphs);
    assert_eq!(d.beats[1].links, other.beats[1].links);
    write(&path, b"{}").unwrap();
    assert!(load(&path).is_err());
}
#[test]
fn full_script() {
    let mut d = Doc::default();
    d.paragraphs=(0..3900).map(|n|if n%10==0{P::new(1,"INT. TOWER - DAY")}else{P::new(2,"Wind rattles the windows of a deserted station. A red light flashes on the instrument panel.")}).collect();
    let l = layout(&d);
    assert_eq!(l.scenes.len(), 390);
    assert!(l.pages > 100);
    assert_eq!(l.page(3899), l.pages);
    for (n, p) in d.paragraphs.iter().enumerate() {
        let row = l.at((n, p.len()));
        assert_eq!(l.lines[row].b, p.len());
        assert!(l.lines[row].y < 960.);
    }
}
#[test]
fn malformed_files() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("bad.fdx");
    for data in [&b"\xff"[..], b"<Bad/>", b"%PDF-broken"] {
        write(&p, data).unwrap();
        assert!(load(&p).is_err())
    }
}
#[test]
fn format_checks() {
    let mut d = Doc::default();
    d.paragraphs = vec![
        P::new(5, " Alone."),
        P::new(5, "Together."),
        P::new(3, "MARK"),
    ];
    assert_eq!(layout(&d).issues, [(0, 0), (0, 4), (1, 3), (2, 2)]);
}
#[test]
fn production() {
    let mut d = Doc::sample();
    d.title = "Rain & Thunder".into();
    d.cover = true;
    d.author = "Pat".into();
    d.numbers = true;
    d.paragraphs[0].scene_number = "12B".into();
    d.tracking = true;
    d.show_colors = true;
    d.mark(1);
    let x = roundtrip(&d);
    assert_eq!(x.author, d.author);
    assert_eq!(x.title, d.title);
    assert_eq!(x.paragraphs[0].scene_number, "12B");
    assert_eq!(x.paragraphs[1].revision, d.active_set);
    assert!(x.tracking && x.show_colors);
    assert_eq!(x.beats[1].links, d.beats[1].links)
}
#[test]
fn fountain() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("draft.fountain");
    let d = Doc::sample();
    write(&p, files::fountain(&d).as_bytes()).unwrap();
    let x = load(&p).unwrap();
    assert_eq!(layout(&d).scenes, layout(&x).scenes);
    assert_eq!(layout(&d).cast, layout(&x).cast)
}

#[test]
fn continuation() {
    let mut d = Doc::default();
    d.paragraphs = vec![
        P::new(3, "FLO"),
        P::new(5, &"Are we there yet? ".repeat(280)),
    ];
    let l = layout(&d);
    assert!(l.pages > 2);
    assert_eq!(l.markers.len(), 2 * (l.pages - 1));
    let s = l
        .lines
        .iter()
        .filter(|l| l.i == 1)
        .map(|l| d.paragraphs[1].part(l.a, l.b))
        .collect::<String>();
    assert_eq!(s, d.paragraphs[1].text);
}
#[test]
fn element_settings() {
    let mut d = Doc::default();
    d.elements[1].left = 2.;
    d.elements[1].next = 3;
    d.replace((0, 0), (0, 0), "INT. TRAIN - DAY\n", true);
    assert_eq!(d.paragraphs[1].k(), 3);
    assert_eq!(layout(&d).lines[0].x, 192.);
}
#[test]
fn blank_screenplay() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("blank.fdxt");
    write(&path, br#"<FinalDraft Template="Yes"><Content><Paragraph Type="Scene Heading"><Text/></Paragraph></Content></FinalDraft>"#).unwrap();
    let d = load(&path).unwrap();
    assert_eq!(d.paragraphs.len(), 1);
    assert!(d.paragraphs[0].text.is_empty());
    assert!(!layout(&d).lines.is_empty());
}
#[test]
fn pdf_with_fdx_suffix() {
    use lopdf::{Document, Stream, dictionary};
    let mut doc = Document::with_version("1.4");
    let pages = doc.new_object_id();
    let font =
        doc.add_object(dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Courier"});
    let resources = doc.add_object(dictionary! {"Font"=>dictionary!{"F1"=>font}});
    let content = doc.add_object(Stream::new(
        dictionary! {},
        b"BT /F1 12 Tf 108 700 Td (INT. STATION - DAY) Tj ET".to_vec(),
    ));
    let page = doc.add_object(dictionary! {"Type"=>"Page","Parent"=>pages,"Contents"=>content});
    doc.objects.insert(pages,dictionary!{"Type"=>"Pages","Kids"=>vec![page.into()],"Count"=>1,"Resources"=>resources,"MediaBox"=>vec![0.into(),0.into(),612.into(),792.into()]}.into());
    let root = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>pages});
    doc.trailer.set("Root", root);
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("misnamed.fdx");
    doc.save(&p).unwrap();
    let d = load(&p).unwrap();
    assert_eq!(d.paragraphs[0].k(), 1);
    assert_eq!(d.paragraphs[0].text, "INT. STATION - DAY");
}
