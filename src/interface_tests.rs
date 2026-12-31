use super::*;
fn frame(app: &mut Studio, ctx: &Context, events: Vec<Event>) -> Option<Rect> {
    let r = RawInput {
        events,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1350., 870.))),
        ..Default::default()
    };
    ctx.run(r, |ctx| app.draw(ctx))
        .platform_output
        .ime
        .map(|v| v.cursor_rect)
}
fn press(k: Key) -> Event {
    Event::Key {
        key: k,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}
fn click(app: &mut Studio, ctx: &Context, p: Pos2) {
    for pressed in [true, false] {
        frame(
            app,
            ctx,
            vec![
                Event::PointerMoved(p),
                Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }
}
#[test]
fn editor_input() {
    let ctx = Context::default();
    let mut app = Studio::new(&ctx);
    app.reset(Doc::default(), None);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    frame(&mut app, &ctx, vec![Event::Text("INT. ROOM - DAY".into())]);
    frame(&mut app, &ctx, vec![press(Key::Enter)]);
    assert_eq!(app.p().k(), 2);
    frame(&mut app, &ctx, vec![press(Key::Tab)]);
    assert_eq!(app.p().k(), 3);
    frame(&mut app, &ctx, vec![Event::Text("MARA".into())]);
    assert_eq!(app.p().text, "MARA");
    frame(&mut app, &ctx, vec![press(Key::Enter)]);
    assert_eq!(app.p().k(), 5);
    frame(&mut app, &ctx, vec![Event::Text("Hello.".into())]);
    assert_eq!(app.p().text, "Hello.");
    click(&mut app, &ctx, pos2(545., 252.));
    assert_eq!(app.cur.0, 0);
    frame(&mut app, &ctx, vec![Event::Text("X".into())]);
    assert!(app.p().text.contains('X'));
    frame(
        &mut app,
        &ctx,
        vec![Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        }],
    );
    assert!(!app.p().text.contains('X'));
    app.reset(Doc::sample(), None);
    for k in 0..10 {
        app.tab = k;
        frame(&mut app, &ctx, vec![]);
    }
    for v in [
        View::Scenes,
        View::Cards,
        View::Beats,
        View::Reports,
        View::Script,
    ] {
        app.view = v;
        frame(&mut app, &ctx, vec![]);
    }
    for s in [
        "Assistant",
        "Revisions",
        "ScriptNote",
        "Numbering",
        "Edit beat",
        "Title Page",
        "Find",
        "Alternate",
        "Collaborate",
        "Tag",
        "Go to",
        "Shortcuts",
    ] {
        app.act(s);
        frame(&mut app, &ctx, vec![]);
        app.panel("")
    }
}
#[test]
fn last_page() {
    let ctx = Context::default();
    let mut app = Studio::new(&ctx);
    let mut d = Doc::default();
    d.paragraphs = vec![P::new(2, "One more step."); 3900];
    app.reset(d, None);
    frame(&mut app, &ctx, vec![]);
    app.jump(3899);
    frame(&mut app, &ctx, vec![]);
    let caret = frame(&mut app, &ctx, vec![Event::Text("End. ".into())]);
    assert_eq!(app.p().text, "End. One more step.");
    assert!(
        caret.is_some_and(|v| v.top() > 130. && v.bottom() < 850.),
        "{caret:?}"
    );
}
#[test]
fn conflicts_and_review() {
    let ctx = Context::default();
    let mut app = Studio::new(&ctx);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("draft.flash");
    files::write(&path, &files::native_bytes(&Doc::default()).unwrap()).unwrap();
    app.open(path.clone());
    assert_eq!(app.path.as_ref(), Some(&path));
    app.insert("Hello!", false, false);
    assert!(app.save("flash", false));
    let data = fs::read(&path).unwrap();
    app.panel.author = "Alex".into();
    app.panel.msg = "Test message".into();
    app.discussion(true).unwrap();
    app.discussion(false).unwrap();
    assert_eq!(app.review.messages[0].body, "Test message");
    assert_eq!(fs::read(&path).unwrap(), data);
    let f = fs::File::options().write(true).open(&path).unwrap();
    f.set_modified(app.stamp.unwrap() + Duration::from_secs(60))
        .unwrap();
    drop(f);
    app.insert("Changed", false, false);
    assert!(!app.save("flash", false));
    assert_eq!(fs::read(&path).unwrap(), data);
}
