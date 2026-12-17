use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    println!("cargo::rerun-if-changed=resources/i18n");

    generate_translations();
}

fn generate_translations() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let root = manifest.join("resources/i18n");
    let mut files = Vec::new();
    collect_properties(&root, &mut files);
    files.sort();

    let mut entries: Vec<(String, String, String)> = Vec::new();
    for file in files {
        let name = file.file_name().and_then(|value| value.to_str()).unwrap_or_default();
        let locale = if name.ends_with("_es.properties") {
            "es"
        } else if name.ends_with("_en.properties") {
            "en"
        } else {
            continue;
        };
        let raw = fs::read_to_string(&file).expect("read properties");
        for (key, value) in parse_properties(&raw) {
            entries.push((locale.to_owned(), key, value));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    entries.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);

    let mut output = String::new();
    output.push_str("pub static TRANSLATIONS: &[(&str, &str, &str)] = &[\n");
    for (locale, key, value) in entries {
        output.push_str(&format!(
            "    ({}, {}, {}),\n",
            rust_string(&locale),
            rust_string(&key),
            rust_string(&value)
        ));
    }
    output.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("out dir"));
    fs::write(out_dir.join("translations.rs"), output).expect("write translations");
}

fn collect_properties(directory: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_properties(&path, files);
        } else if path.extension().and_then(|value| value.to_str()) == Some("properties") {
            files.push(path);
        }
    }
}

fn parse_properties(content: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut current = String::new();
    for raw_line in content.lines() {
        let line = raw_line.trim_end_matches('\r');
        let trimmed = line.trim_start();
        if current.is_empty() && (trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!')) {
            continue;
        }
        current.push_str(line);
        if has_continuation(&current) {
            current.pop();
            continue;
        }
        let logical = std::mem::take(&mut current);
        let trimmed = logical.trim_start();
        if let Some((key, value)) = trimmed.split_once('=') {
            let key = unescape(key.trim());
            let value = unescape(value.trim_start());
            if !key.is_empty() {
                result.push((key, value));
            }
        }
    }
    if !current.trim().is_empty() {
        if let Some((key, value)) = current.trim_start().split_once('=') {
            let key = unescape(key.trim());
            let value = unescape(value.trim_start());
            if !key.is_empty() {
                result.push((key, value));
            }
        }
    }
    result
}

fn has_continuation(value: &str) -> bool {
    let count = value.chars().rev().take_while(|ch| *ch == '\\').count();
    count % 2 == 1
}

fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.peek().copied() {
            Some('n') => {
                chars.next();
                out.push('\n');
            }
            Some('r') => {
                chars.next();
                out.push('\r');
            }
            Some('t') => {
                chars.next();
                out.push('\t');
            }
            Some('u') => {
                chars.next();
                let mut hex = String::new();
                for _ in 0..4 {
                    if let Some(next) = chars.next() {
                        hex.push(next);
                    }
                }
                if let Ok(code) = u32::from_str_radix(&hex, 16) {
                    if let Some(decoded) = char::from_u32(code) {
                        out.push(decoded);
                    }
                }
            }
            Some(other) => {
                chars.next();
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

fn rust_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
