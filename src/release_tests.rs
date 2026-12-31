use super::*;
use storage::Storage;
use welcome::Start;

#[test]
fn feature_length_preview_updates_after_edits() {
    let ctx = Context::default();
    let mut app = Studio::new(&ctx);
    let mut d = Doc::default();
    d.paragraphs = (0..6000)
        .map(|i| match i % 20 {
            0 => P::new(12, "Outline"),
            1 => P::new(1, "INT. STUDIO - DAY"),
            _ => P::new(
                2,
                "The monitor flickers. A voice breaks through the static.",
            ),
        })
        .collect();
    let started = Instant::now();
    app.reset(d, None);
    eprintln!(
        "6,000 paragraphs, {} pages, layout {:?}",
        app.layout.pages,
        started.elapsed()
    );
    assert_eq!(app.layout.outlines.len(), 300);
    app.jump(5999);
    draw(&mut app, &ctx, vec![]);
    app.act("Preview");
    draw(&mut app, &ctx, vec![]);
    let cache = app.preview_cache.as_ref().unwrap().as_ptr();
    app.preview_page = app.layout.pages - 1;
    draw(&mut app, &ctx, vec![]);
    assert_eq!(cache, app.preview_cache.as_ref().unwrap().as_ptr());
    app.proof = false;
    app.insert("Fresh ", false, false);
    assert!(app.preview_cache.is_none());
    app.act("Preview");
    draw(&mut app, &ctx, vec![]);
    assert!(
        app.preview_cache
            .as_ref()
            .unwrap()
            .iter()
            .flatten()
            .any(|row| row.2.starts_with("Fresh "))
    );
}

fn draw(app: &mut Studio, ctx: &Context, events: Vec<Event>) {
    let _ = ctx.run(
        RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(760., 550.))),
            ..Default::default()
        },
        |ctx| app.draw(ctx),
    );
}
#[test]
fn onboarding_and_replay_preserve_writer_work() {
    let ctx = Context::default();
    let mut a = Studio::new(&ctx);
    a.start = Start::Welcome;
    a.store.prefs.writer = "Asha".into();
    a.welcome_done(&ctx, true);
    for step in 0..10 {
        for tried in [false, true] {
            a.tour_step(step, tried);
            draw(&mut a, &ctx, vec![Event::Text("DO NOT INSERT".into())]);
            assert!(!a.dirty);
            assert!(!a.p().text.contains("DO NOT"));
        }
    }
    a.finish_tour();
    assert_eq!(a.start, Start::Writing);
    assert_eq!(a.doc.paragraphs.len(), 1);
    assert_eq!(a.p().text, "");
    assert_eq!(a.doc.author, "Asha");
    assert_eq!(a.layout.words, 0);
    assert!(a.undo.is_empty());
    let next = Storage::at(a.store.base.clone());
    assert!(next.prefs.onboarded && next.prefs.center);
    a.insert("INT. MY DRAFT", false, false);
    let cur = a.cur;
    a.act("Tutorial");
    a.tour_step(7, true);
    a.act("New");
    a.finish_tour();
    assert_eq!(a.cur, cur);
    assert_eq!(a.p().text, "INT. MY DRAFT");
    assert!(a.dirty);
    a.history(true);
    assert_eq!(a.p().text, "");
    a.welcome_done(&ctx, false);
    assert!(a.tour.is_none() && a.p().text.is_empty());
    a.act("Short Film");
    assert_eq!(a.doc.beats.len(), 3);
    a.act("Television");
    assert_eq!(a.cur, (1, 0));
    a.act("New");
    assert!(a.doc.beats.is_empty() && a.p().text.is_empty());
}
#[test]
fn compact_workspace_and_preferences() {
    let ctx = Context::default();
    let mut a = Studio::new(&ctx);
    for theme in 1..=2 {
        a.store.prefs.theme = theme;
        a.apply_prefs(&ctx);
        for start in [Start::Splash, Start::Welcome, Start::Home, Start::Writing] {
            a.start = start;
            draw(&mut a, &ctx, vec![]);
        }
        for n in 0..10 {
            a.tab = n;
            draw(&mut a, &ctx, vec![]);
        }
        a.act("Preferences");
        for n in 0..9 {
            a.category = n;
            draw(&mut a, &ctx, vec![]);
        }
        a.panel("");
        for action in [
            "History",
            "Lock Pages",
            "Clear Marks",
            "Page Setup",
            "Preview",
        ] {
            a.act(action);
            draw(&mut a, &ctx, vec![]);
            a.panel("");
        }
        a.proof = false;
    }
}
#[test]
fn preferences_persist_and_validate() {
    let mut profile = Storage::init(true);
    let p = &mut profile.prefs;
    p.keep = 0;
    p.seconds = 0;
    p.theme = 200;
    p.shortcuts = vec![88];
    for n in 0..18 {
        p.remember(Path::new(&format!("draft-{n}.flash")))
    }
    profile.persist().unwrap();
    let second = Storage::at(profile.base.clone());
    assert_eq!(second.prefs.recent.len(), 12);
    assert_eq!(
        (second.prefs.keep, second.prefs.seconds, second.prefs.theme),
        (2, 1, 2)
    );
    assert_eq!(second.prefs.shortcuts.len(), 4);
    fs::write(profile.base.join("Settings/preferences.json"), b"broken").unwrap();
    let third = Storage::at(profile.base.clone());
    assert!(!third.warning.is_empty() && !third.prefs.onboarded);
}
#[test]
fn concurrent_recovery_and_fallback() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().to_path_buf();
    let a = Storage::at(base.clone());
    let mut b = Storage::at(base.clone());
    assert_ne!(a.recovery, b.recovery);
    let mut d = Doc::default();
    d.title = "First".into();
    a.autosave(&d).unwrap();
    d.title = "Second".into();
    a.autosave(&d).unwrap();
    b.autosave(&d).unwrap();
    fs::write(&a.recovery, b"truncated").unwrap();
    drop(a);
    let mut reopened = Storage::at(base.clone());
    assert_eq!(reopened.recover(None).unwrap().title, "First");
    assert!(reopened.warning.contains("prior autosave"));
    reopened.clear();
    assert!(reopened.recover(None).is_none());
    assert_eq!(b.recover(None).unwrap().title, "Second");
    b.clear();
    let old = base.join("legacy.flash");
    fs::write(&old, serde_json::to_vec(&d).unwrap()).unwrap();
    assert_eq!(b.recover(Some(&old)).unwrap().title, "Second");
    b.clear();
    assert!(b.recover(Some(&old)).is_none());
}
#[test]
fn backup_rotation_damaged_file_and_external_edit() {
    let mut store = Storage::init(true);
    store.prefs.keep = 3;
    let path = store.base.join("Test.flash");
    let mut d = Doc::default();
    for j in 0..7 {
        d.title = format!("Story{j}");
        store.save(&path, j > 0, &d).unwrap();
    }
    store.versions();
    assert_eq!(store.versions.len(), 3);
    assert_eq!(store.restored.as_ref().unwrap().title, "Story6");
    store.select(2);
    assert_eq!(store.restored.as_ref().unwrap().title, "Story4");
    let changed = fs::read_to_string(&path)
        .unwrap()
        .replace("Story6", "Story9");
    fs::write(&path, &changed).unwrap();
    assert!(files::load(&path).is_err());
    assert!(store.save(&path, true, &d).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), changed);
    fs::remove_file(&path).unwrap();
    assert!(store.save(&path, true, &d).is_err());
}
#[test]
fn restore_scene_and_undo() {
    let ctx = Context::default();
    let mut a = Studio::new(&ctx);
    a.reset(Doc::sample(), None);
    let start = a.layout.scenes[0];
    let end = a.layout.scenes[1];
    let scene = a.doc.paragraphs[start..end].to_vec();
    assert!(a.checkpoint("deleted-scene"));
    a.doc.paragraphs.drain(start..end);
    a.jump(0);
    a.changed();
    let remaining = a.doc.paragraphs.clone();
    a.act("History");
    a.restore(Some(start));
    assert_eq!(a.doc.paragraphs[remaining.len()..], scene);
    assert!(a.dirty);
    a.history(true);
    assert_eq!(a.doc.paragraphs, remaining);
    a.restore(None);
    assert_eq!(a.doc.paragraphs, Doc::sample().paragraphs);
}
#[test]
fn locked_pages_and_fdx_exchange() {
    let mut d = Doc::default();
    d.paragraphs = vec![P::new(2, "Wind rattles the shutters."); 102];
    d.header = "Draft & {title}".into();
    d.footer = "Page {page}".into();
    d.paragraphs[1].note = "Add a breath".into();
    d.paragraphs[2].alternatives = vec!["Another line".into()];
    let before = layout(&d);
    assert!(before.pages > 2);
    let anchor = before.lines.iter().find(|l| l.page == 1).unwrap().i;
    d.page_lock(&before, true);
    assert_eq!(layout(&d).labels, before.labels);
    d.replace((0, 0), (0, 0), &"Rain.\n".repeat(16), false);
    let after = layout(&d);
    assert_eq!(&after.labels[..3], ["1", "1A", "2"]);
    assert_eq!(after.page(anchor + 16), 3);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.fdx");
    files::write(&path, files::xml(&d).as_bytes()).unwrap();
    let out = files::load(&path).unwrap();
    assert_eq!(out.header, d.header);
    assert_eq!(out.footer, d.footer);
    assert_eq!(out.paragraphs[17].note, d.paragraphs[17].note);
    assert_eq!(
        out.paragraphs[18].alternatives,
        d.paragraphs[18].alternatives
    );
    assert!(out.locked);
    assert_eq!(layout(&out).labels, after.labels);
    d.page_lock(&after, false);
    assert_eq!(layout(&d).labels[1], "2");
}
#[test]
fn export_routes_and_pdf_contents() {
    let ctx = Context::default();
    let mut a = Studio::new(&ctx);
    let mut d = Doc::sample();
    d.cover = true;
    d.contact = "Studio 7\nFirst floor".into();
    d.header = "Flash {page}".into();
    d.footer = "Draft".into();
    d.watermark = "Proof".into();
    d.highlight = "ASHA".into();
    d.paragraphs.extend([P::new(3, "ASHA"), P::new(5, "Voice")]);
    a.reset(d, None);
    let pages = print::pages(&a.doc, &a.layout, None);
    assert_eq!(pages.len(), a.layout.pages + 1);
    let contact = pages[0].iter().find(|v| v.2 == "Studio 7").unwrap();
    let address = pages[0].iter().find(|v| v.2 == "First floor").unwrap();
    assert_eq!(address.1 - contact.1, 16.);
    let path = a.store.base.join("title.fdx");
    files::write(&path, &a.export_bytes("fdx").unwrap()).unwrap();
    assert_eq!(files::load(&path).unwrap().contact, a.doc.contact);
    for t in ["Flash 1", "Draft", "Proof"] {
        assert!(pages[1].iter().any(|v| v.2 == t));
    }
    assert!(
        pages
            .iter()
            .flatten()
            .any(|r| r.2 == "Voice" && r.3.contains("Highlight"))
    );
    for command in ["PDF", "FDX", "FDXT", "Fountain", "TXT"] {
        a.act(command);
        let fmt = command.to_lowercase();
        assert_eq!(a.notice, format!("dialog.{fmt}"));
        let bytes = a.export_bytes(&fmt).unwrap();
        if fmt == "pdf" {
            let pdf = lopdf::Document::load_mem(&bytes).unwrap();
            assert_eq!(pdf.get_pages().len(), pages.len());
            assert!(pdf.extract_text(&[2]).unwrap().contains("Flash 1"));
        } else {
            let s = String::from_utf8(bytes).unwrap();
            assert!(s.contains("ASHA"));
            if fmt == "fdxt" {
                assert!(s.contains("Template=\"Yes\""))
            }
        }
    }
}
#[test]
fn indic_clusters_and_vector_pdf() {
    use unicode_segmentation::UnicodeSegmentation;
    let mut d = Doc::default();
    for text in [
        "नमस्ते दुनिया",
        "வணக்கம் உலகம்",
        "తెలుగు",
        "മലയാളം",
        "ಕನ್ನಡ",
        "বাংলা",
        "MARA नमस्ते",
    ] {
        let run = shaping::shape(text).expect("Windows Nirmala UI");
        assert!(
            !run.glyphs.is_empty() && run.glyphs.iter().all(|g| g.id != 0),
            "{text}"
        );
        assert_eq!(run.stops.len(), text.chars().count() + 1);
        let mut stops = vec![0];
        for g in text.graphemes(true) {
            stops.push(stops.last().unwrap() + g.chars().count())
        }
        for (a, b) in wrap(text, 2) {
            assert!(stops.contains(&a) && stops.contains(&b));
        }
        for x in 0..100 {
            assert!(stops.contains(&shaping::hit(text, x as f32)));
        }
        d.paragraphs.push(P::new(2, text));
    }
    let pdf = lopdf::Document::load_mem(&export::pdf(&d, &layout(&d)).unwrap()).unwrap();
    let stream = pdf.get_page_content(pdf.get_pages()[&1]).unwrap();
    let s = String::from_utf8(stream).unwrap();
    assert_eq!(s.matches("/ActualText").count(), 7);
    assert!(s.contains(" c\n"));
}

#[test]
fn all_ribbon_routes_and_element_choices() {
    let ctx = Context::default();
    let mut a = Studio::new(&ctx);
    let mut seen = std::collections::BTreeSet::new();
    for tab in 0..10 {
        for (_, commands) in ui::groups(tab) {
            for &command in *commands {
                if !seen.insert(command) {
                    continue;
                }
                assert!(
                    include_str!("../docs/FEATURE-MATRIX.md").contains(&format!("`{command}`")),
                    "Missing {command}"
                );
                // Native dialogs and external effects are covered separately.
                if matches!(
                    command,
                    "Element"
                        | "Open"
                        | "Compare"
                        | "Print"
                        | "Cut"
                        | "Copy"
                        | "Paste"
                        | "Read"
                        | "Spelling"
                ) {
                    continue;
                }
                a.reset(Doc::sample(), None);
                a.act(command);
                draw(&mut a, &ctx, vec![]);
                a.pending.clear();
                a.finish_tour();
                a.panel("");
            }
        }
    }
    assert!(seen.len() > 70);
    for (index, kind) in K.iter().enumerate() {
        a.reset(Doc::default(), None);
        a.act(kind);
        assert_eq!(a.view, View::Script);
        assert_eq!(a.p().k(), index, "{kind}");
    }
}
#[test]
fn first_save_keeps_history_and_damaged_file_offers_copy() {
    let ctx = Context::default();
    let mut a = Studio::new(&ctx);
    a.insert("INT. BEFORE", false, false);
    assert!(a.checkpoint("manual"));
    a.insert(" - DAY", false, false);
    let p = a.store.base.join("main.flash");
    a.store.save(&p, false, &a.doc).unwrap();
    a.store.versions();
    assert_eq!(a.store.versions.len(), 2);
    fs::write(&p, b"{").unwrap();
    a.reset(Doc::default(), None);
    a.open(p.clone());
    assert_eq!(&a.panel.name, "Recover backup?");
    assert_eq!(
        a.store.restored.as_ref().unwrap().paragraphs[0].text,
        "INT. BEFORE - DAY"
    );
    assert_eq!(fs::read(&p).unwrap(), b"{");
    draw(&mut a, &ctx, vec![]);
}
#[test]
fn keyboard_quick_actions_and_grapheme_editing() {
    let ctx = Context::default();
    let mut a = Studio::new(&ctx);
    let key = |key, modifiers| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    draw(&mut a, &ctx, vec![]);
    draw(&mut a, &ctx, vec![key(Key::Num2, Modifiers::CTRL)]);
    assert_eq!(a.p().k(), 2);
    draw(
        &mut a,
        &ctx,
        vec![Event::Ime(ImeEvent::Commit("कि".into()))],
    );
    assert_eq!(a.cur, (0, 2));
    draw(&mut a, &ctx, vec![key(Key::ArrowLeft, Modifiers::NONE)]);
    assert_eq!(a.cur, (0, 0));
    draw(&mut a, &ctx, vec![key(Key::Delete, Modifiers::NONE)]);
    assert!(a.p().text.is_empty());
    a.store.prefs.correct = true;
    draw(
        &mut a,
        &ctx,
        vec![Event::Text("teh".into()), Event::Text(" ".into())],
    );
    assert_eq!(a.p().text, "the ");
    a.store.prefs.shortcuts[0] = 8;
    draw(&mut a, &ctx, vec![key(Key::F1, Modifiers::NONE)]);
    assert_eq!(a.panel.name, "History");
}
