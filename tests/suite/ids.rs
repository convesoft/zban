//! The ID prefix that `zban init` writes, and the prefixes it refuses.

use std::fs;

use crate::common::{stderr, temp_dir, zban};

// @mara verifies REQ-MERGE-SAFE-IDS
#[test]
fn init_without_prefix_writes_zb() {
    let dir = temp_dir();
    let root = dir.path();
    let output = zban(root, &["init"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        fs::read_to_string(root.join(".zban/config.toml")).unwrap(),
        "format_version = 1\nprefix = \"zb\"\n"
    );

    let dir = temp_dir();
    let root = dir.path();
    let output = zban(root, &["init", "--prefix", "web2"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        fs::read_to_string(root.join(".zban/config.toml")).unwrap(),
        "format_version = 1\nprefix = \"web2\"\n"
    );
}

// @mara verifies REQ-MERGE-SAFE-IDS
#[test]
fn init_rejects_an_invalid_prefix_without_creating_zban() {
    let dir = temp_dir();
    let root = dir.path();
    for prefix in ["", "Zb", "2b", "z-b", "z_b", "toolongpx", "zé"] {
        let output = zban(root, &["init", "--prefix", prefix]);
        assert_eq!(output.status.code(), Some(1), "{prefix:?}");
        assert!(stderr(&output).contains("invalid_value"), "{prefix:?}");
        assert!(!root.join(".zban").exists(), "{prefix:?}");
    }
}
