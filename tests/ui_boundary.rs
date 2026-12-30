//! Keep the generic GPUI adapter usable by a window with no open document.
use std::{fs, path::Path};

fn check(path: &Path) {
    for entry in fs::read_dir(path).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            check(&path);
            continue;
        }
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        for token in [
            "crate::app",
            "markion::",
            "MarkionApp",
            "super::app",
            "MarkdownDocument",
        ] {
            assert!(
                !source.contains(token),
                "domain reference {token} in {}",
                path.display()
            );
        }
    }
}

#[test]
fn desktop_widgets_have_no_editor_imports() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    check(&root.join("src/ui"));
    check(&root.join("crates/ui/src"));
    assert!(root.join("assets/icons/ui/LICENSE.lucide").is_file());
    let manifest = include_str!("../crates/ui/Cargo.toml");
    assert!(!manifest.contains("dependencies"));
}
