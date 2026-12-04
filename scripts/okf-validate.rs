//! Validate OKF frontmatter and reserved-file shape for content documents.
//!
//! Usage:
//!
//! ```text
//! rust-script scripts/okf-validate.rs [--root <path>]
//! ```
//!
//! Checks every direct `*.md` child of `adr/`, `chats/`, `notes/`, and
//! `reports/`:
//!
//! - required frontmatter keys: `type`, `title`, `description`, `tags`,
//!   `generated` (`by` and `at`);
//! - `generated.at` is RFC 3339 with an explicit numeric offset (no `Z`);
//! - `tags` is 1-5 lowercase kebab-case values;
//! - `type` and `status` are in the values allowed by `AGENTS.md`;
//! - the first body line is an `##` heading.
//!
//! Reserved files (`index.md`, `log.md`) are checked separately: no
//! frontmatter and a leading `#` heading. `templates/` is skipped because it
//! contains placeholders.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const CONTENT_DIRS: [&str; 4] = ["adr", "chats", "notes", "reports"];
const TYPES: [&str; 5] = ["Note", "Chat", "Reference", "ADR", "Report"];
const STATUSES: [&str; 4] = ["draft", "review", "approved", "deprecated"];

#[derive(Debug)]
struct Failure {
    file: String,
    message: String,
}

fn main() -> ExitCode {
    match run() {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("okf-validate: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<usize, String> {
    let mut root = PathBuf::from(".");
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => {
                let value = args.next().ok_or("--root requires a path")?;
                root = PathBuf::from(value);
            }
            "--help" | "-h" => {
                println!("Usage: okf-validate.rs [--root <path>]");
                return Ok(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    let mut checked = 0usize;
    let mut failures = Vec::new();
    for dir in CONTENT_DIRS {
        let path = root.join(dir);
        if !path.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&path).map_err(|e| format!("read {}: {e}", path.display()))? {
            let entry = entry.map_err(|e| format!("read {}: {e}", path.display()))?;
            let file = entry.path();
            if file.extension().and_then(|ext| ext.to_str()) != Some("md") {
                continue;
            }
            let name = file
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            let text = fs::read_to_string(&file)
                .map_err(|e| format!("read {}: {e}", file.display()))?;
            if name == "index.md" || name == "log.md" {
                checked += 1;
                if let Err(message) = validate_reserved(&text) {
                    failures.push(Failure { file: display(&file), message });
                }
                continue;
            }
            checked += 1;
            if let Err(message) = validate_concept(&text) {
                failures.push(Failure { file: display(&file), message });
            }
        }
    }

    for failure in &failures {
        eprintln!("{}: {}", failure.file, failure.message);
    }
    if failures.is_empty() {
        println!("okf-validate: {checked} files OK");
    } else {
        eprintln!("okf-validate: {} error(s) in {checked} files", failures.len());
    }
    Ok(failures.len())
}

fn display(path: &Path) -> String {
    path.display().to_string()
}

fn validate_reserved(text: &str) -> Result<(), String> {
    if text.starts_with("---\n") {
        return Err("reserved file must not have frontmatter".into());
    }
    let first = text.lines().find(|line| !line.trim().is_empty()).unwrap_or("");
    if !first.starts_with("# ") {
        return Err(format!("reserved file must start with an H1, found: {first:.40}"));
    }
    Ok(())
}

fn validate_concept(text: &str) -> Result<(), String> {
    let (frontmatter, body) = split_frontmatter(text)?;
    let fields = top_level_fields(frontmatter);

    for key in ["type", "title", "description"] {
        if fields.get(key).is_none_or(|value| value.is_empty()) {
            return Err(format!("missing or empty `{key}`"));
        }
    }
    let kind = fields.get("type").copied().unwrap_or_default();
    if !TYPES.contains(&kind) {
        return Err(format!("unsupported type: {kind}"));
    }
    if let Some(status) = fields.get("status") {
        if !STATUSES.contains(status) {
            return Err(format!("unsupported status: {status}"));
        }
    }

    let tags = tag_values(frontmatter);
    if tags.is_empty() || tags.len() > 5 {
        return Err(format!("tags must contain 1-5 values, found {}", tags.len()));
    }
    for tag in &tags {
        if !is_kebab(tag) {
            return Err(format!("tag is not lowercase kebab-case: {tag}"));
        }
    }

    let generated = generated_values(frontmatter)?;
    if generated.0.is_empty() {
        return Err("generated.by is missing or empty".into());
    }
    if !is_rfc3339_with_offset(&generated.1) {
        return Err(format!(
            "generated.at must be RFC 3339 with an explicit offset: {}",
            generated.1
        ));
    }

    let first = body.lines().find(|line| !line.trim().is_empty()).unwrap_or("");
    if !first.starts_with("## ") {
        return Err(format!("first body line must be an H2, found: {first:.40}"));
    }
    Ok(())
}

fn split_frontmatter(text: &str) -> Result<(&str, &str), String> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or("frontmatter must start with ---")?;
    let end = rest
        .find("\n---\n")
        .ok_or("frontmatter is not closed with ---")?;
    Ok((&rest[..end], &rest[end + 5..]))
}

fn top_level_fields(frontmatter: &str) -> std::collections::BTreeMap<&str, &str> {
    let mut fields = std::collections::BTreeMap::new();
    for line in frontmatter.lines() {
        if line.starts_with(' ') || line.starts_with('\t') {
            continue;
        }
        if let Some((key, value)) = line.split_once(':') {
            fields.insert(key.trim(), unquote(value.trim()));
        }
    }
    fields
}

fn tag_values(frontmatter: &str) -> Vec<&str> {
    let mut tags = Vec::new();
    let mut inside = false;
    for line in frontmatter.lines() {
        if line.trim() == "tags:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if let Some(item) = line.trim().strip_prefix("- ") {
            tags.push(unquote(item.trim()));
            continue;
        }
        if !line.starts_with(' ') {
            break;
        }
    }
    tags
}

fn generated_values(frontmatter: &str) -> Result<(&str, &str), String> {
    let mut inside = false;
    let mut by = "";
    let mut at = "";
    for line in frontmatter.lines() {
        if line.trim() == "generated:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if !line.starts_with(' ') {
            break;
        }
        let Some((key, value)) = line.trim().split_once(':') else {
            continue;
        };
        match key.trim() {
            "by" => by = unquote(value.trim()),
            "at" => at = unquote(value.trim()),
            _ => {}
        }
    }
    if !inside {
        return Err("missing generated block".into());
    }
    Ok((by, at))
}

fn unquote(value: &str) -> &str {
    value.trim_matches('"').trim_matches('\'')
}

fn is_kebab(tag: &str) -> bool {
    if tag.is_empty() || tag.starts_with('-') || tag.ends_with('-') {
        return false;
    }
    let mut previous_dash = false;
    for byte in tag.bytes() {
        match byte {
            b'a'..=b'z' | b'0'..=b'9' => previous_dash = false,
            b'-' if !previous_dash => previous_dash = true,
            _ => return false,
        }
    }
    true
}

fn is_rfc3339_with_offset(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 25 {
        return false;
    }
    let date_ok = bytes.get(4) == Some(&b'-')
        && bytes.get(7) == Some(&b'-')
        && bytes.get(10) == Some(&b'T')
        && bytes.get(13) == Some(&b':')
        && bytes.get(16) == Some(&b':');
    if !date_ok {
        return false;
    }
    let digits = |range: std::ops::Range<usize>| {
        bytes
            .get(range)
            .is_some_and(|slice| slice.iter().all(u8::is_ascii_digit))
    };
    if !(digits(0..4) && digits(5..7) && digits(8..10) && digits(11..13) && digits(14..16) && digits(17..19)) {
        return false;
    }
    let offset = &bytes[bytes.len() - 6..];
    (offset[0] == b'+' || offset[0] == b'-')
        && offset[3] == b':'
        && offset[1].is_ascii_digit()
        && offset[2].is_ascii_digit()
        && offset[4].is_ascii_digit()
        && offset[5].is_ascii_digit()
}
