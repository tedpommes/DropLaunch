//! Where DropLaunch writes, checked in its source. Next to DropLaunch.exe there are four folders:
//! the maps (Maps), SteamCMD, the server files (Server_Files) and everything else DropLaunch keeps
//! (DropLaunch-data). These are the ways a file could end up somewhere else:
//! - the system's temp folder (`temp_dir()`);
//! - the exe's own folder (`current_exe()`, `base_dir()`): only for finding the data folder, the
//!   update swapping the exe, and reading .dladdon files put next to the exe;
//! - a save dialog without a start folder: Windows opens it wherever it likes (often next to the
//!   exe), so each one starts in the data folder's Saved files.
//!
//! Test code is left out: it works in temp folders on purpose. Comments are left out too.

use std::path::{Path, PathBuf};

/// A line of code: the file (inside src, with `/`), its line number and the text.
struct Line {
    file: String,
    n: usize,
    text: String,
}

impl std::fmt::Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "src/{}:{}: {}", self.file, self.n, self.text.trim())
    }
}

/// Every source file's lines that aren't tests or comments, per file.
fn sources() -> Vec<Vec<Line>> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut paths = Vec::new();
    walk(&src, &mut paths);
    paths.sort();
    paths
        .iter()
        .map(|path| {
            let file = path.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
            outside_tests(&file, &std::fs::read_to_string(path).unwrap())
        })
        .collect()
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// `#[cfg(test)]`, `#[cfg(all(test, windows))]` (not `#[cfg(not(test))]`).
fn only_in_tests(line: &str) -> bool {
    let line = line.trim();
    line.starts_with("#[cfg(") && !line.contains("not(") && line.split(|c: char| !c.is_alphanumeric() && c != '_').any(|word| word == "test")
}

/// A test-only `mod` ends a file's real code; a test-only item before it (a helper only the tests
/// use) ends at its closing brace at the start of a line.
fn outside_tests(file: &str, text: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut lines = text.lines().enumerate();
    while let Some((i, line)) = lines.next() {
        if only_in_tests(line) {
            let Some((_, item)) = lines.next() else { break };
            if item.trim_start().starts_with("mod ") {
                break;
            }
            // An item inside something else (a field, a line) is just its own line; a top-level
            // one (a helper function) ends at a `}` at the start of a line.
            let nested = line.starts_with(char::is_whitespace);
            if !nested && !(item.trim_end().ends_with('}') || item.trim_end().ends_with(';')) {
                for (_, skipped) in lines.by_ref() {
                    if skipped == "}" {
                        break;
                    }
                }
            }
            continue;
        }
        if line.trim_start().starts_with("//") {
            continue;
        }
        out.push(Line { file: file.to_string(), n: i + 1, text: line.to_string() });
    }
    out
}

fn found(hits: Vec<&Line>) -> String {
    hits.iter().map(|l| l.to_string()).collect::<Vec<_>>().join("\n")
}

/// The scan sees DropLaunch's code (so the checks below can't pass on nothing).
#[test]
fn the_source_is_read() {
    let sources = sources();
    assert!(sources.len() > 30, "only {} source files", sources.len());
    let all: Vec<&Line> = sources.iter().flatten().collect();
    assert!(all.iter().any(|l| l.file == "config.rs" && l.text.contains("DATA_FOLDER")));
    assert!(all.iter().any(|l| l.text.contains("blocking_save_file()")), "no save dialogs found");
    // Test code isn't in it.
    assert!(!all.iter().any(|l| l.text.contains("fn the_player_list_goes_out_without_addresses")));
    assert!(only_in_tests("#[cfg(test)]") && only_in_tests("#[cfg(all(test, windows))]"));
    assert!(!only_in_tests("#[cfg(not(test))]") && !only_in_tests("#[cfg(windows)]") && !only_in_tests("#[cfg(feature = \"tests\")]"));
}

#[test]
fn nothing_goes_to_the_temp_folder() {
    let sources = sources();
    let hits: Vec<&Line> = sources.iter().flatten().filter(|l| l.text.contains("temp_dir()")).collect();
    assert!(hits.is_empty(), "DropLaunch keeps its files in DropLaunch-data, not in the system's temp folder:\n{}", found(hits));
}

#[test]
fn the_exe_folder_is_only_used_to_find_the_data_folder() {
    // (file, what may be there): config.rs finds the data folder next to the exe; the updater
    // swaps the exe itself; add-on files put next to the exe are read (found, not written).
    const ALLOWED: [(&str, &str); 3] = [("config.rs", ""), ("updater.rs", "current_exe()"), ("commands.rs", "addons::found(")];
    let sources = sources();
    let hits: Vec<&Line> = sources
        .iter()
        .flatten()
        .filter(|l| l.text.contains("current_exe()") || l.text.contains("base_dir()"))
        .filter(|l| !ALLOWED.iter().any(|(file, what)| l.file == *file && l.text.contains(what)))
        .collect();
    assert!(hits.is_empty(), "the exe's folder only holds Maps, SteamCMD, Server_Files and DropLaunch-data: write into the data folder instead:\n{}", found(hits));
}

#[test]
fn save_dialogs_start_in_the_data_folder() {
    let mut hits = Vec::new();
    for lines in sources() {
        for (i, line) in lines.iter().enumerate() {
            if !line.text.contains("blocking_save_file()") {
                continue;
            }
            // The dialog's chain: from `.dialog()` down to here.
            let start = lines[..i].iter().rposition(|l| l.text.contains(".dialog()")).unwrap_or(i);
            if !lines[start..=i].iter().any(|l| l.text.contains(".set_directory(")) {
                hits.push(line.to_string());
            }
        }
    }
    assert!(hits.is_empty(), "a save dialog without .set_directory(state.saved_dir()) opens wherever Windows likes, often next to the exe:\n{}", hits.join("\n"));
}
