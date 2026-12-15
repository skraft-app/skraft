//! A crash's report as it leaves the user's computer (docs/io/autosave.md#the-crashs-report): a
//! report is posted as a public GitHub issue, so it is cleaned where it is made — the paths of
//! the machine that compiled the app cut to their crate, the user's folder, name and file names
//! masked — and its issue keeps only the app's frames, in an address GitHub still takes once its
//! sign-in page has wrapped it.

/// The extensions of the files a user opens, saves or exports: their names are masked.
const DOCUMENT_EXTENSIONS: [&str; 10] = ["skraft", "skp", "step", "stp", "stl", "3mf", "pdf", "png", "jpg", "jpeg"];

/// What a masked file name becomes, its extension kept.
const MASKED_FILE: &str = "<file>";

/// What the user's name becomes.
const MASKED_USER: &str = "<user>";

/// The longest issue address sent: GitHub answers 500 or 414 from some 7 KB, and signed out,
/// its sign-in page takes the address again encoded (`return_to`), about twice as long.
pub(crate) const MAX_ISSUE_URL: usize = 2500;

/// `text` as it may leave the computer: the build's paths cut to their crate, and on the desktop
/// the user's folder as `~` and their name masked; the documents' names masked.
pub(crate) fn cleaned(text: &str) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    let home = dirs::home_dir().map(|h| h.to_string_lossy().into_owned());
    #[cfg(target_arch = "wasm32")]
    let home: Option<String> = None;
    cleaned_with(text, home.as_deref())
}

fn cleaned_with(text: &str, home: Option<&str>) -> String {
    let mut out: String = text.lines().map(|l| urls_shortened(&build_paths_cut(l))).collect::<Vec<_>>().join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    if let Some(home) = home.filter(|h| h.len() > 1) {
        // As written, with `/` (Windows), and escaped (a `Debug` string: `"C:\\Users\\jean"`).
        // A whole folder only: not `/Users/bob` in `/Users/bobby`.
        for variant in [home.to_owned(), home.replace('\\', "/"), home.replace('\\', "\\\\")] {
            out = words_replaced(&out, &variant, "~");
        }
        let name = home.rsplit(['/', '\\']).next().unwrap_or_default();
        if name.chars().count() >= 3 {
            out = words_replaced(&out, name, MASKED_USER);
        }
    }
    file_names_masked(&out)
}

/// A line's paths of the machine that compiled the app cut to what follows their crate's root:
/// a dependency's `~/.cargo/registry/src/index.crates.io-…/egui-0.33.0/src/x.rs` as
/// `egui-0.33.0/src/x.rs`, a git one's from its checkout, the standard library's
/// (`/rustc/<hash>/library/…`, `…/lib/rustlib/src/rust/library/…`) as `library/…`.
fn build_paths_cut(line: &str) -> String {
    // The marker, then how many folders after it are cut too.
    const MARKERS: [(&str, usize); 4] = [("registry/src/", 1), ("git/checkouts/", 0), ("lib/rustlib/src/rust/", 0), ("/rustc/", 1)];
    let mut line = line.to_owned();
    for (marker, folders) in MARKERS {
        while let Some(at) = line.find(marker) {
            // The path starts after the last blank, bracket or quote before the marker.
            let start = line[..at].rfind([' ', '\t', '(', '"', '\'', '`', '<']).map_or(0, |i| i + 1);
            let mut end = at + marker.len();
            for _ in 0..folders {
                match line[end..].find('/') {
                    Some(slash) => end += slash + 1,
                    None => break,
                }
            }
            line.replace_range(start..end, "");
        }
    }
    line
}

/// A line's web addresses as their file's name: a web stack's
/// `https://try.skraft.app/pkg/skraft_bg.wasm:wasm-function[12]:0x1a` as
/// `skraft_bg.wasm:wasm-function[12]:0x1a` — the page's host says nothing of the crash.
fn urls_shortened(line: &str) -> String {
    let mut line = line.to_owned();
    while let Some(at) = line.find("://") {
        let start = line[..at].rfind([' ', '\t', '(', '"', '\'', '`', '<', '@']).map_or(0, |i| i + 1);
        let end = line[at..].find([' ', '\t', ')', '"', '\'', '`', '>']).map_or(line.len(), |i| at + i);
        let file = line[at + 3..end].rsplit('/').next().unwrap_or_default().to_owned();
        line.replace_range(start..end, &file);
    }
    line
}

/// `text` with `word` replaced where it stands alone (not inside a longer word).
fn words_replaced(text: &str, word: &str, by: &str) -> String {
    let is_word_char = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(word) {
        let before = rest[..at].chars().next_back();
        let after = rest[at + word.len()..].chars().next();
        out.push_str(&rest[..at]);
        if before.is_some_and(is_word_char) || after.is_some_and(is_word_char) {
            out.push_str(word);
        } else {
            out.push_str(by);
        }
        rest = &rest[at + word.len()..];
    }
    out.push_str(rest);
    out
}

/// `text` with the names of the documents masked, their folder and extension kept:
/// `~/Plans/Cuisine Dupont.skraft` as `~/Plans/<file>.skraft`.
fn file_names_masked(text: &str) -> String {
    text.lines().map(line_file_names_masked).collect::<Vec<_>>().join("\n") + if text.ends_with('\n') { "\n" } else { "" }
}

fn line_file_names_masked(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut done = 0;
    for (dot, _) in line.match_indices('.') {
        if dot < done {
            continue;
        }
        let after = &line[dot + 1..];
        let Some(extension) = DOCUMENT_EXTENSIONS.iter().find(|e| {
            after.len() >= e.len()
                && after.is_char_boundary(e.len())
                && after[..e.len()].eq_ignore_ascii_case(e)
                && !after[e.len()..].chars().next().is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-'))
        }) else {
            continue;
        };
        let start = name_start(&line[done..dot]) + done;
        let name = &line[start..dot];
        if name.is_empty() || name == MASKED_FILE {
            continue;
        }
        out.push_str(&line[done..start]);
        out.push_str(MASKED_FILE);
        out.push('.');
        out.push_str(&after[..extension.len()]);
        done = dot + 1 + extension.len();
    }
    out.push_str(&line[done..]);
    out
}

/// Where the file name that ends `before` starts: after its folder's separator, its quote or
/// its bracket — blanks included, a name may hold some —, or, with none of those or with a
/// `: ` in between (a message, not a path), after the last blank.
fn name_start(before: &str) -> usize {
    let strong = before.rfind(['/', '\\', '"', '\'', '`', '«', '(', '[']).map(|i| i + before[i..].chars().next().map_or(1, char::len_utf8));
    let weak = before.rfind([' ', '\t']).map_or(0, |i| i + 1);
    let start = match strong {
        Some(s) if !before[s..].contains(": ") => s,
        Some(s) => s.max(weak),
        None => weak,
    };
    // Not the blanks after a quote or a bracket.
    start + (before[start..].len() - before[start..].trim_start().len())
}

/// `report` for an issue: its backtrace's frames of the app's code only, each run of others as
/// one `…`, the lines too long cut; the rest as it is.
pub(crate) fn compact(report: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut lines = report.lines().peekable();
    let mut skipped = false;
    while let Some(line) = lines.next() {
        if !is_frame(line) {
            out.push(shortened(line));
            continue;
        }
        // A frame: its symbol, then where it is (`at …`), if known.
        let mut frame = vec![line];
        while let Some(at) = lines.next_if(|l| l.trim_start().starts_with("at ")) {
            frame.push(at);
        }
        if frame.iter().any(|l| is_ours(l)) {
            if skipped {
                out.push("   …".to_owned());
                skipped = false;
            }
            out.extend(frame.into_iter().map(shortened));
        } else {
            skipped = true;
        }
    }
    if skipped {
        out.push("   …".to_owned());
    }
    out.join("\n")
}

/// A backtrace's frame: `  12: symbol`.
fn is_frame(line: &str) -> bool {
    let trimmed = line.trim_start();
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && trimmed[digits..].starts_with(": ")
}

/// A frame's line of the app's code: its file in the workspace (`./…`, a path rustc was given
/// relative), or — no file known, a release build — its symbol in one of the app's crates. Not a
/// generic function of another crate called with the app's types (`call_once<skraft::…>`).
fn is_ours(line: &str) -> bool {
    let trimmed = line.trim_start();
    if let Some(path) = trimmed.strip_prefix("at ") {
        return ["./", "apps/", "crates/"].iter().any(|p| path.starts_with(p));
    }
    let symbol = trimmed.split_once(": ").map_or("", |(_, s)| s);
    symbol.starts_with("skraft") || symbol.starts_with("<skraft")
}

/// `line` cut to 160 characters.
fn shortened(line: &str) -> String {
    match line.char_indices().nth(160) {
        Some((at, _)) => format!("{}…", &line[..at]),
        None => line.to_owned(),
    }
}

/// `text` in an address: its bytes but the unreserved ones in `%XX`.
fn url_encoded(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => char::from(b).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// A new issue at `issues` (its `/issues/new` address), titled `title`, its body: `notice` (an
/// HTML comment, not shown once sent), `intro` with room to answer, then the compact `report`
/// — cut, its end then `cut` (where the whole one is), to keep under [`MAX_ISSUE_URL`].
pub(crate) fn issue_url(issues: &str, title: &str, notice: &str, intro: &str, report: &str, cut: &str) -> String {
    let url = |report: &str| {
        let body = format!("<!-- {notice} -->\n\n{intro}\n\n\n\n```\n{report}\n```");
        format!("{issues}?title={}&body={}", url_encoded(title), url_encoded(&body))
    };
    let report = compact(report);
    let whole = url(&report);
    if whole.len() <= MAX_ISSUE_URL {
        return whole;
    }
    let lines: Vec<&str> = report.lines().collect();
    for keep in (1..lines.len()).rev() {
        let candidate = url(&format!("{}\n{cut}", lines[..keep].join("\n")));
        if candidate.len() <= MAX_ISSUE_URL {
            return candidate;
        }
    }
    // Its first line alone is too long: cut too.
    let first: Vec<char> = lines.first().copied().unwrap_or_default().chars().collect();
    let mut keep = first.len();
    loop {
        keep = keep * 3 / 4;
        let candidate = url(&format!("{}…\n{cut}", first[..keep].iter().collect::<String>()));
        if candidate.len() <= MAX_ISSUE_URL || keep == 0 {
            return candidate;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_build_paths_are_cut_to_their_crate() {
        let text = "panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui-0.33.0/src/ui.rs:12:5:\n\
                    \x20            at /rustc/8bab26f4f68e0e26f0bb7960be334d5b520ea452/library/std/src/panicking.rs:833:13\n\
                    \x20            at /Users/x/.rustup/toolchains/1.97.1-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/panicking.rs:259:5\n\
                    \x20            at /Users/runner/.cargo/git/checkouts/winit-1a2b3c/0cb567f/src/lib.rs:3:1\n\
                    \x20            at ./apps/skraft/src/main.rs:18:15";
        assert_eq!(
            cleaned_with(text, None),
            "panicked at egui-0.33.0/src/ui.rs:12:5:\n\
             \x20            at library/std/src/panicking.rs:833:13\n\
             \x20            at library/core/src/panicking.rs:259:5\n\
             \x20            at winit-1a2b3c/0cb567f/src/lib.rs:3:1\n\
             \x20            at ./apps/skraft/src/main.rs:18:15"
        );
    }

    #[test]
    fn a_web_stack_keeps_its_files_names() {
        let text = "    at skraft::f (https://try.skraft.app/pkg/skraft_bg.wasm:wasm-function[12]:0x1a)\n\
                    f@http://192.168.1.2:8080/pkg/skraft.js:12:3";
        assert_eq!(cleaned_with(text, None), "    at skraft::f (skraft_bg.wasm:wasm-function[12]:0x1a)\nf@skraft.js:12:3");
    }

    #[test]
    fn the_users_folder_and_name_are_masked() {
        let home = Some("/Users/jeanne");
        assert_eq!(cleaned_with("open /Users/jeanne/Plans/a.txt: denied", home), "open ~/Plans/a.txt: denied");
        assert_eq!(cleaned_with("owner jeanne, not jeannette", home), "owner <user>, not jeannette");
        let windows = Some(r"C:\Users\Jeanne");
        assert_eq!(cleaned_with(r#"Os { path: "C:\\Users\\Jeanne\\x.txt" }"#, windows), r#"Os { path: "~\\x.txt" }"#);
        assert_eq!(cleaned_with(r"C:\Users\Jeanne\x.txt and C:/Users/Jeanne/y.txt", windows), r"~\x.txt and ~/y.txt");
    }

    #[test]
    fn the_documents_names_are_masked() {
        let home = Some("/Users/jeanne");
        assert_eq!(
            cleaned_with("cannot open /Users/jeanne/Mes plans/Cuisine Dupont.skraft", home),
            "cannot open ~/Mes plans/<file>.skraft"
        );
        assert_eq!(cleaned_with("read « Cuisine Dupont.SKP » failed", None), "read « <file>.SKP » failed");
        assert_eq!(cleaned_with("error: Dupont.step: bad header", None), "error: <file>.step: bad header");
        assert_eq!(cleaned_with(r#"path: "C:\\Plans\\Table.pdf""#, None), r#"path: "C:\\Plans\\<file>.pdf""#);
        // Not a document: a host, a source file, an extension alone.
        for text in ["see try.skraft.app", "at apps/skraft/src/main.rs:1", "a .skraft file", "<file>.skraft"] {
            assert_eq!(cleaned_with(text, None), text);
        }
    }

    #[test]
    fn an_issue_keeps_the_apps_frames() {
        let report = "Skraft 0.0.16 (macos-aarch64) — 2026-12-15 14:51:49 UTC\n\
                      panic: boom\nat apps/skraft/src/app/command_run.rs:320:34\n\nbacktrace:\n\
                      \x20  0: std::backtrace_rs::backtrace::libunwind::trace\n\
                      \x20            at library/std/src/../../backtrace/src/backtrace/libunwind.rs:117:9\n\
                      \x20  1: std::panicking::panic_with_hook\n\
                      \x20 11: app_command\n\
                      \x20            at ./apps/skraft/src/app/command_run.rs:320:34\n\
                      \x20  5: call_once<skraft::app::f::{closure_env#0}, ()>\n\
                      \x20            at library/core/src/ops/function.rs:250:5\n\
                      \x20 26: <unknown>\n\
                      \x20 27: <unknown>\n\
                      \x20 41: skraft::main";
        assert_eq!(
            compact(report),
            "Skraft 0.0.16 (macos-aarch64) — 2026-12-15 14:51:49 UTC\n\
             panic: boom\nat apps/skraft/src/app/command_run.rs:320:34\n\nbacktrace:\n\
             \x20  …\n\
             \x20 11: app_command\n\
             \x20            at ./apps/skraft/src/app/command_run.rs:320:34\n\
             \x20  …\n\
             \x20 41: skraft::main"
        );
    }

    #[test]
    fn an_address_encodes_all_but_the_unreserved() {
        assert_eq!(url_encoded("a b&é~"), "a%20b%26%C3%A9~");
    }

    #[test]
    fn an_issue_fits_github() {
        let mut report = "Skraft 0.0.16\npanic: boom\n\nbacktrace:\n".to_owned();
        for i in 0..300 {
            report.push_str(&format!(
                "  {i}: skraft::module_{i}::function (a: &str, b: u32)\n             at ./apps/skraft/src/x.rs:{i}:1\n"
            ));
        }
        let url = issue_url("https://github.com/o/r/issues/new", "Crash: boom", "Public: read it.", "What I did:", &report, "(cut)");
        assert!(url.len() <= MAX_ISSUE_URL);
        assert!(url.contains(&url_encoded("panic: boom")) && url.ends_with(&url_encoded("(cut)\n```")));
        let long = "x".repeat(10_000);
        assert!(issue_url("https://github.com/o/r/issues/new", "t", "n", "i", &long, "(cut)").len() <= MAX_ISSUE_URL);
        let short = issue_url("https://github.com/o/r/issues/new", "t", "n", "i", "panic: boom", "(cut)");
        assert!(!short.contains(&url_encoded("(cut)")));
    }
}
