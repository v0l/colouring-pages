use std::fs;

#[test]
fn no_checkout_ref_comes_from_the_tag_input() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/workflows");
    let mut seen = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if !matches!(path.extension().and_then(|e| e.to_str()), Some("yml" | "yaml")) {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with("ref:") {
                seen += 1;
                assert!(!line.contains("inputs.tag"), "{}: {}", path.display(), line);
            }
        }
    }
    assert!(seen > 0);
}
