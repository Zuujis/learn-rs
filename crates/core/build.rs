//! Puts every file under `content/` into the program, so adding a lesson is only adding a file.

use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("set by cargo")).join("../../content");
    println!("cargo::rerun-if-changed=../../content");
    let mut files = Vec::new();
    for subject in fs::read_dir(&root).expect("content/ exists") {
        let subject = subject.expect("readable entry").path();
        if !subject.is_dir() {
            continue;
        }
        for lesson in fs::read_dir(&subject).expect("readable subject folder") {
            let lesson = lesson.expect("readable entry").path();
            if lesson.extension().is_some_and(|e| e == "toml") {
                files.push(lesson);
            }
        }
    }
    files.sort();
    let mut out = String::from("pub const FILES: &[(&str, &str, &str)] = &[\n");
    for file in &files {
        let subject = file.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()).expect("UTF-8 name");
        let name = file.file_stem().and_then(|n| n.to_str()).expect("UTF-8 name");
        let path = file.to_str().expect("UTF-8 path");
        out.push_str(&format!("    ({subject:?}, {name:?}, include_str!({path:?})),\n"));
    }
    out.push_str("];\n");
    let target = PathBuf::from(env::var("OUT_DIR").expect("set by cargo")).join("content.rs");
    fs::write(target, out).expect("OUT_DIR is writable");
}
