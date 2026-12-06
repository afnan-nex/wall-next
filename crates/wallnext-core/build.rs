use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn git(args: &[&str], root: &PathBuf) -> String {
    Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest
        .ancestors()
        .nth(2)
        .map(|p| p.to_path_buf())
        .unwrap_or(manifest);
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=WALLNEXT_VERSION");
    println!("cargo:rerun-if-env-changed=WALLNEXT_COMMIT");
    println!("cargo:rerun-if-env-changed=WALLNEXT_AUTHOR");
    println!("cargo:rerun-if-env-changed=WALLNEXT_COPYRIGHT");
    println!("cargo:rerun-if-env-changed=WALLNEXT_REPOSITORY");
    println!("cargo:rerun-if-env-changed=WALLNEXT_SUPPORT");
    println!("cargo:rerun-if-changed=../../release/identity.json");

    let version = std::env::var("WALLNEXT_VERSION").unwrap_or_else(|_| "2.0.0".into());
    let commit =
        std::env::var("WALLNEXT_COMMIT").unwrap_or_else(|_| git(&["rev-parse", "HEAD"], &root));
    let mut author = String::from("AFNAN (@afnan-nex)");
    let mut copyright = String::from("Copyright (c) 2026 AFNAN (afnan-nex)");
    let mut repository = String::from("https://github.com/afnan-nex/wall-next");
    let mut support = String::from("https://github.com/afnan-nex/wall-next/issues");
    if let Ok(text) = fs::read_to_string(root.join("release/identity.json")) {
        // Minimal extraction: the file is tiny, stable JSON written by the owner.
        if let Some(value) = json_string(&text, "author") {
            if !value.is_empty() {
                author = value;
            }
        }
        if let Some(value) = json_string(&text, "copyright") {
            if !value.is_empty() {
                copyright = value;
            }
        }
        if let Some(value) = json_string(&text, "repository") {
            repository = value;
        }
        if let Some(value) = json_string(&text, "support_url") {
            support = value;
        }
    }
    if let Ok(value) = std::env::var("WALLNEXT_AUTHOR") {
        author = value;
    }
    if let Ok(value) = std::env::var("WALLNEXT_COPYRIGHT") {
        copyright = value;
    }
    if let Ok(value) = std::env::var("WALLNEXT_REPOSITORY") {
        repository = value;
    }
    if let Ok(value) = std::env::var("WALLNEXT_SUPPORT") {
        support = value;
    }
    println!("cargo:rustc-env=WALLNEXT_VERSION={version}");
    println!("cargo:rustc-env=WALLNEXT_COMMIT={commit}");
    println!("cargo:rustc-env=WALLNEXT_AUTHOR={author}");
    println!("cargo:rustc-env=WALLNEXT_COPYRIGHT={copyright}");
    println!("cargo:rustc-env=WALLNEXT_REPOSITORY={repository}");
    println!("cargo:rustc-env=WALLNEXT_SUPPORT={support}");
    println!("cargo:rustc-env=WALLNEXT_ROOT={}", root.display());
}

fn json_string(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = text.find(&needle)? + needle.len();
    let rest = &text[start..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    if !rest.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = rest[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            },
            other => out.push(other),
        }
    }
    None
}
