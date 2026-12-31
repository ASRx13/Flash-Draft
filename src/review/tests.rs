use super::*;

fn client(path: &Path, author: &str) -> Studio {
    let mut a = Studio::new(&Context::default());
    a.open(path.into());
    assert!(a.path.is_some(), "{}", a.notice);
    a.act("Collaborate");
    a.panel.author = author.into();
    a
}

#[test]
fn two_process_handoff() {
    const VAR: &str = "FLASH_DRAFT_TEST_PEER";
    if let Some(p) = std::env::var_os(VAR) {
        let mut peer = client(Path::new(&p), "Second writer");
        assert!(peer.claim_writing().is_err());
        peer.discussion(false).unwrap();
        assert_eq!(peer.review.messages.len(), 1);
        peer.review.reply = peer.review.messages[0].id.clone();
        peer.panel.msg = "I can hear you.".into();
        peer.discussion(true).unwrap();
        peer.insert("Local edit", false, false);
        assert!(!peer.save("flash", false));
        assert!(peer.notice.contains("locked"), "{}", peer.notice);
        assert!(peer.reload_shared().is_err());
        assert!(peer.dirty && peer.p().text.contains("Local edit"));
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("Shared test.flash");
    files::write(&path, &files::native_bytes(&Doc::sample()).unwrap()).unwrap();
    let mut a = client(&path, "First writer");
    a.claim_writing().unwrap();
    a.panel.msg = "Radio check".into();
    a.discussion(true).unwrap();
    let before = fs::read(&path).unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "review::tests::two_process_handoff",
            "--nocapture",
        ])
        .env(VAR, &path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    a.panel("");
    a.poll_review();
    assert!(a.review.unread);
    let id = a.review.messages[0].id.clone();
    assert_eq!(a.review.messages[1].parent, id);
    assert_eq!(a.review.messages[1].body, "I can hear you.");
    a.post_review(Some((&id, true))).unwrap();
    let mut b = client(&path, "Second writer");
    b.poll_review();
    assert!(b.review.messages[0].resolved);
    b.post_review(Some((&id, false))).unwrap();
    a.discussion(false).unwrap();
    assert!(!a.review.messages[0].resolved);
    a.insert("Fresh ", false, false);
    assert!(a.save("flash", false), "{}", a.notice);
    drop(a);
    assert!(b.claim_writing().is_err());
    b.reload_shared().unwrap();
    assert!(b.p().text.starts_with("Fresh "));
    b.claim_writing().unwrap();
    b.insert("Handoff ", false, false);
    assert!(b.save("flash", false));
    assert!(
        files::load(&path).unwrap().paragraphs[0]
            .text
            .starts_with("Handoff Fresh ")
    );
}

#[test]
fn legacy_comments_and_torn_record() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("Test.flash");
    files::write(&path, &files::native_bytes(&Doc::default()).unwrap()).unwrap();
    let mut a = client(&path, "Mira");
    let log = path.with_extension("flash.review.jsonl");
    fs::write(
        &log,
        "{\"author\":\"Sam\",\"body\":\"Original\",\"page\":2}\n{",
    )
    .unwrap();
    a.discussion(false).unwrap();
    assert_eq!(a.review.skipped, 1);
    a.review.reply = a.review.messages[0].id.clone();
    a.panel.msg = "नमस्ते\nSecond line".into();
    a.discussion(true).unwrap();
    assert_eq!(a.review.messages.len(), 2);
    assert_eq!(a.review.messages[1].parent, "legacy-0");
    let before = fs::read(log.clone()).unwrap();
    a.panel.msg = "x".repeat(2001);
    assert!(a.discussion(true).is_err());
    assert_eq!(fs::read(log).unwrap(), before);
}
