mod common;
use deckstride::{
    document::{Document, natural_cmp, read_frame, validate_frame},
    settings,
};
#[test]
fn natural_order_handles_arbitrary_digit_lengths_and_ties() {
    let mut names = vec![
        "slide10.png",
        "slide2.png",
        "slide01.png",
        "slide1.png",
        "slide999999999999999999999999.png",
        "é2.png",
        "é10.png",
    ];
    names.sort_by(|a, b| natural_cmp(a, b));
    assert_eq!(
        names,
        vec![
            "slide01.png",
            "slide1.png",
            "slide2.png",
            "slide10.png",
            "slide999999999999999999999999.png",
            "é2.png",
            "é10.png"
        ]
    );
    assert!(natural_cmp("a", "a2").is_lt());
    assert!(natural_cmp("B", "a").is_gt());
}
#[test]
fn folder_notes_order_and_cache_integrity() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("deck");
    std::fs::create_dir(&dir).unwrap();
    common::image(&dir.join("slide10.png"), [255, 0, 0, 255]);
    common::image(&dir.join("slide2.png"), [0, 255, 0, 255]);
    std::fs::write(
        dir.join("notes.json"),
        r#"{"slide2.png":"global","slide10.png":"last"}"#,
    )
    .unwrap();
    std::fs::write(dir.join("slide2.txt"), "sidecar").unwrap();
    let doc = Document::open(&dir, temp.path().join("cache")).unwrap();
    assert_eq!(doc.info.names, vec!["slide2.png", "slide10.png"]);
    assert_eq!(doc.info.notes, vec!["sidecar", "last"]);
    let before = std::fs::read(dir.join("slide2.png")).unwrap();
    let first = doc.render(0, 320).unwrap();
    let cached = doc.render(0, 320).unwrap();
    assert_eq!(first.rgba, cached.rgba);
    assert_eq!(read_frame(&first.info.path).unwrap().2, first.rgba);
    let mut damaged = std::fs::read(&first.info.path).unwrap();
    damaged[20] ^= 1;
    std::fs::write(&first.info.path, damaged).unwrap();
    assert!(read_frame(&first.info.path).is_err());
    let repaired = doc.render(0, 320).unwrap();
    assert_eq!(repaired.rgba, first.rgba);
    assert_eq!(std::fs::read(dir.join("slide2.png")).unwrap(), before);
    assert!(doc.render(5, 320).is_err());
}
#[test]
fn missing_conflicting_and_bad_notes_do_not_block_images() {
    let temp = tempfile::tempdir().unwrap();
    common::image(&temp.path().join("a.png"), [0, 0, 255, 255]);
    std::fs::write(temp.path().join("notes.toml"), "\"a.png\" = \"from toml\"").unwrap();
    let load = || Document::open(temp.path(), temp.path().join("cache")).unwrap();
    assert_eq!(load().info.notes[0], "from toml");
    std::fs::write(temp.path().join("a.txt"), "").unwrap();
    assert_eq!(load().info.notes[0], "");
    std::fs::write(temp.path().join("notes.json"), "broken").unwrap();
    assert_ne!(load().info.warnings, [] as [std::string::String; 0]);
    std::fs::remove_file(temp.path().join("notes.toml")).unwrap();
    assert_ne!(load().info.warnings, [] as [std::string::String; 0]);
    std::fs::write(temp.path().join("a.txt"), [255]).unwrap();
    assert!(load().info.warnings.len() >= 2);
}
#[test]
fn pdf_renders_actual_pages_and_extracts_annotation_notes() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("sample.pdf");
    common::pdf(&path);
    let bytes = std::fs::read(&path).unwrap();
    let doc = Document::open(&path, temp.path().join("cache")).unwrap();
    assert_eq!(doc.info.names.len(), 2);
    assert!(doc.info.notes[0].contains("Speaker note"));
    let first = doc.render(0, 320).unwrap();
    let second = doc.render(1, 320).unwrap();
    assert_ne!(first.rgba, second.rgba);
    assert_eq!((first.info.width, first.info.height), (320, 180));
    assert_eq!(bytes, std::fs::read(path).unwrap());
}
#[test]
fn invalid_sources_and_frames_are_rejected() {
    let temp = tempfile::tempdir().unwrap();
    assert!(Document::open(temp.path(), temp.path().join("cache")).is_err());
    let path = temp.path().join("bad.pdf");
    std::fs::write(&path, b"not a pdf").unwrap();
    assert!(Document::open(&path, temp.path().join("cache")).is_err());
    std::fs::write(&path, b"small").unwrap();
    assert!(read_frame(&path).is_err());
    assert!(validate_frame(0, 1, 0).is_err());
    assert!(validate_frame(1, 1, 3).is_err());
    assert!(validate_frame(4097, 1, 4097 * 4).is_err());
    assert!(validate_frame(1, 1, 4).is_ok());
    assert_ne!(
        settings::project_key(&path),
        settings::project_key(temp.path())
    );
}

#[test]
fn fast_open_defers_notes_and_versioned_examples_are_valid() {
    let temp = tempfile::tempdir().unwrap();
    common::image(&temp.path().join("slide.png"), [0, 255, 0, 255]);
    std::fs::write(temp.path().join("slide.txt"), "Deferred note").unwrap();
    let fast = Document::open_slides(temp.path(), temp.path().join("cache")).unwrap();
    assert_eq!(fast.info.notes, vec![""]);
    assert_ne!(fast.render(0, 320).unwrap().rgba, [] as [u8; 0]);
    let notes = Document::open(temp.path(), temp.path().join("cache")).unwrap();
    assert_eq!(notes.info.notes, vec!["Deferred note"]);
    let settings: settings::Settings = toml::from_str(include_str!(
        "../../../docs/interfaces/examples/settings-v1.toml"
    ))
    .unwrap();
    settings.validate().unwrap();
    let manifest: serde_json::Value = serde_json::from_str(include_str!(
        "../../../docs/interfaces/examples/extraction-v2.json"
    ))
    .unwrap();
    assert_eq!(manifest["version"], 2);
    assert_eq!(manifest["width"], 1280);
    assert_eq!(manifest["source_id"].as_str().unwrap().len(), 32);
    // The written manifest matches the documented example's fields.
    let rendered = fast.render(0, 320).unwrap();
    let written: serde_json::Value = serde_json::from_slice(
        &std::fs::read(rendered.info.path.with_file_name("0-320-extraction.json")).unwrap(),
    )
    .unwrap();
    let keys = |v: &serde_json::Value| {
        let mut k: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        k.sort();
        k
    };
    assert_eq!(keys(&written), keys(&manifest));
    assert_eq!(written["source_id"], rendered.info.identity.as_str());
}

#[test]
fn reused_pdf_render_cache_matches_fresh_rendering_across_resets() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("sample.pdf");
    common::pdf(&path);
    let shared = Document::open_slides(&path, temp.path().join("shared")).unwrap();
    // Distinct edges force real renders, crossing the periodic cache reset.
    let renders: Vec<_> = (0..40)
        .map(|i| shared.render(i % 2, 160 + i as u32).unwrap())
        .collect();
    for (i, frame) in renders.iter().enumerate().step_by(13) {
        let fresh = Document::open_slides(&path, temp.path().join(format!("fresh{i}"))).unwrap();
        let expected = fresh.render(i % 2, 160 + i as u32).unwrap();
        assert_eq!(
            (frame.info.width, frame.info.height),
            (expected.info.width, expected.info.height)
        );
        assert_eq!(frame.rgba, expected.rgba, "render {i} differs");
    }
}

#[test]
fn cached_or_render_previews_then_reports_exact_hits() {
    let temp = tempfile::tempdir().unwrap();
    common::image(&temp.path().join("slide.png"), [0, 0, 255, 255]);
    let doc = Document::open_slides(temp.path(), temp.path().join("cache")).unwrap();
    assert!(doc.cached(0, 1024).unwrap().is_none());
    let (preview, hit) = doc.cached_or_render(0, 1024, 320).unwrap();
    assert!(!hit);
    assert_eq!(preview.info.width.max(preview.info.height), 320);
    assert!(doc.cached(0, 1024).unwrap().is_none());
    let (again, hit) = doc.cached_or_render(0, 1024, 320).unwrap();
    assert!(!hit, "a reused preview is not an exact hit");
    assert_eq!(again.rgba, preview.rgba);
    let full = doc.render(0, 1024).unwrap();
    let (exact, hit) = doc.cached_or_render(0, 1024, 320).unwrap();
    assert!(hit);
    assert_eq!(exact.rgba, full.rgba);
    assert_eq!(read_frame(&exact.info.path).unwrap().2, full.rgba);
    assert!(doc.cached_or_render(1, 1024, 320).is_err());
}

#[test]
fn slide_artifacts_use_the_documented_raw_frame_v2_layout() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("sample.pdf");
    common::pdf(&path);
    let doc = Document::open_slides(&path, temp.path().join("cache")).unwrap();
    let frame = doc.render(1, 320).unwrap();
    let name = frame.info.path.file_name().unwrap().to_string_lossy();
    assert_eq!(name, "1-320-hayro09-straight.rgba");
    let bytes = std::fs::read(&frame.info.path).unwrap();
    let (w, h) = (frame.info.width as usize, frame.info.height as usize);
    assert_eq!(bytes.len(), 8 + w * h * 4 + 4);
    assert_eq!(&bytes[..4], &frame.info.width.to_le_bytes());
    assert_eq!(&bytes[4..8], &frame.info.height.to_le_bytes());
    assert_eq!(&bytes[8..bytes.len() - 4], frame.rgba.as_slice());
    let crc = crc32fast::hash(&bytes[..bytes.len() - 4]);
    assert_eq!(&bytes[bytes.len() - 4..], &crc.to_le_bytes());
    // Truncation and a damaged trailer are both rejected, then regenerated.
    std::fs::write(&frame.info.path, &bytes[..bytes.len() - 1]).unwrap();
    assert!(read_frame(&frame.info.path).is_err());
    let mut damaged = bytes.clone();
    *damaged.last_mut().unwrap() ^= 1;
    std::fs::write(&frame.info.path, damaged).unwrap();
    assert!(read_frame(&frame.info.path).is_err());
    assert!(doc.cached(1, 320).unwrap().is_none());
    assert_eq!(doc.render(1, 320).unwrap().rgba, frame.rgba);
    assert_eq!(std::fs::read(&frame.info.path).unwrap(), bytes);
}
