//! Where `zban init` creates a project.

use std::fs;

use crate::common::{stderr, stdout, temp_dir, zban};

// @mara verifies REQ-ONE-FILE
#[test]
fn init_creates_the_project_once() {
    let dir = temp_dir();
    let root = dir.path();
    let output = zban(root, &["init"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("ID prefix zb"));
    assert!(root.join(".zban/config.toml").is_file());
    assert!(!root.join(".zban/archive").exists());
    assert_eq!(fs::read_dir(root.join(".zban")).unwrap().count(), 1);

    let output = zban(root, &["init", "--prefix", "web"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("project_exists"));
    assert_eq!(
        fs::read_to_string(root.join(".zban/config.toml")).unwrap(),
        "format_version = 1\nprefix = \"zb\"\n"
    );
}

// @mara verifies REQ-ONE-FILE
#[test]
fn init_uses_the_directory_option() {
    let dir = temp_dir();
    let root = dir.path();
    fs::create_dir_all(root.join("a/b")).unwrap();
    let output = zban(&root.join("a"), &["-C", "b", "init"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(root.join("a/b/.zban/config.toml").is_file());

    let output = zban(
        root,
        &["init", "--directory", root.join("a").to_str().unwrap()],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(root.join("a/.zban/config.toml").is_file());
    assert!(!root.join(".zban").exists());

    let output = zban(root, &["-C", "missing", "init"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("[io]"));
}
