//! The guide's scenarios played (docs/guide.md):
//!
//! - `skraft-guide check [scenario…]`: headless, as the tests do, saying which step fails;
//! - `skraft-guide shots --port <port> [--language <language>] [scenario…]`: against the app
//!   listening on `port` (`scripts/guide-shots.sh` launches it, in that language), the images
//!   written to `guide/images/<language>/` (default `fr`);
//! - `skraft-guide ping --port <port>`: does that app answer?
//! - `skraft-guide show <scenario>`: headless, each call's answer printed — to write one;
//! - `skraft-guide save <folder> [scenario…]`: headless, each scenario's model written to
//!   `<folder>/<scenario>.skraft` — real files to start from (the fuzzing's seeds, docs/tests.md);
//! - `skraft-guide status <language>`: what its translation lacks, page by page — the French
//!   segments to translate, with their marks, and the translations gone stale;
//! - `skraft-guide labels <language>`: the interface's words the French pages quote, each with
//!   its catalog key(s) and its text in `language` — what a translation quotes instead;
//! - `skraft-guide catalogs`: what the interface's catalogs that may lag lack
//!   (docs/ui/texts.md#catching-up).
//!
//! All the scenarios, or the ones named.

use std::path::Path;
use std::process::ExitCode;

use skraft_control::{Answer, Call, Outcome};
use skraft_guide::{App, Headless, Scenario, Target, guide_dir, play, scenarios};

/// A target whose answers are printed.
struct Showing<T>(T);

impl<T: Target> Target for Showing<T> {
    fn call(&mut self, call: &Call) -> Outcome {
        let outcome = self.0.call(call);
        match &outcome {
            Ok(Answer::Json(v)) => println!("{} {}\n  → {v}", call.method, call.params),
            Ok(Answer::Png(png)) => println!("{} → an image of {} bytes", call.method, png.len()),
            Err(e) => println!("{} {}\n  → error: {}", call.method, call.params, e.message()),
        }
        outcome
    }

    fn shot(&mut self, name: &str, ui: Option<&skraft_guide::UiShot>, pointer: bool) -> Result<(), String> {
        println!("shot {name}{}", ui.map_or(String::new(), |u| format!(" (around {})", u.around.join(" + "))));
        self.0.shot(name, ui, pointer)
    }

    fn windowed(&self) -> bool {
        self.0.windowed()
    }

    fn language(&self) -> &str {
        self.0.language()
    }
}

const USAGE: &str = "usage: skraft-guide check [scenario…] | skraft-guide shots --port <port> [--language <language>] [scenario…] | skraft-guide ping --port <port> | skraft-guide show <scenario> | skraft-guide save <folder> [scenario…] | skraft-guide status <language> | skraft-guide labels <language> | skraft-guide catalogs";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

/// Whether every scenario played.
fn run(args: Vec<String>) -> Result<bool, String> {
    let (command, mut rest) = args.split_first().map(|(c, r)| (c.as_str(), r.to_vec())).ok_or(USAGE)?;
    if command == "status" || command == "labels" {
        let [language] = rest.as_slice() else { return Err(USAGE.into()) };
        return if command == "status" { translation_status(language) } else { labels_in(language) };
    }
    if command == "catalogs" {
        let lag: Vec<String> =
            skraft_i18n::available_locales().iter().filter(|l| skraft_i18n::may_lag(l)).flat_map(|l| skraft_i18n::lag(l)).collect();
        lag.iter().for_each(|l| println!("{l}"));
        return Ok(lag.is_empty());
    }
    if command == "save" {
        let (dir, names) = rest.split_first().ok_or(USAGE)?;
        return save(Path::new(dir), &chosen(names)?);
    }
    let language = match rest.iter().position(|a| a == "--language") {
        Some(at) => {
            let l = rest.get(at + 1).cloned().ok_or(USAGE)?;
            rest.drain(at..at + 2);
            l
        }
        None => "fr".to_string(),
    };
    let port = match command {
        "check" | "show" => None,
        "shots" | "ping" => {
            let at = rest.iter().position(|a| a == "--port").ok_or(USAGE)?;
            let port = rest.get(at + 1).and_then(|p| p.parse::<u16>().ok()).ok_or(USAGE)?;
            rest.drain(at..at + 2);
            Some(port)
        }
        _ => return Err(format!("unknown command {command:?}; {USAGE}")),
    };
    if command == "ping" {
        return App::connect(port.expect("asked"), &language, guide_dir().join("images").join(&language)).map(|_| true);
    }
    // `shots --show`: each answer of the app printed, as `show` does headless.
    let show = rest.iter().any(|a| a == "--show");
    rest.retain(|a| a != "--show");
    let chosen = chosen(&rest)?;
    if command == "show" {
        let [s] = chosen.as_slice() else { return Err(USAGE.into()) };
        let played = play(s, &mut Showing(Headless::default()));
        if let Err(e) = &played {
            println!("FAIL  {e}");
        }
        return Ok(played.is_ok());
    }
    let mut app = match port {
        Some(port) => Some(App::connect(port, &language, guide_dir().join("images").join(&language))?),
        None => None,
    };
    let mut all_played = true;
    for s in &chosen {
        let played = match &mut app {
            Some(app) if show => app.fresh_document().and_then(|_| play(s, &mut Showing(&mut *app))),
            Some(app) => app.fresh_document().and_then(|_| play(s, app)),
            None => play(s, &mut Headless::default()),
        };
        match played {
            Ok(()) => println!("ok    {}", s.name),
            Err(e) => {
                println!("FAIL  {e}");
                all_played = false;
            }
        }
    }
    Ok(all_played)
}

/// `save <folder> [scenario…]`: each scenario played headless, its model written to
/// `<folder>/<scenario>.skraft`; whether every scenario played.
fn save(dir: &Path, chosen: &[Scenario]) -> Result<bool, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut all_played = true;
    for s in chosen {
        let mut headless = Headless::default();
        if let Err(e) = play(s, &mut headless) {
            println!("FAIL  {e}");
            all_played = false;
            continue;
        }
        let path = dir.join(format!("{}.skraft", s.name));
        let bytes = headless.editor.document().to_file().map_err(|e| format!("{}: {e}", s.name))?;
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("saved {}", path.display());
    }
    Ok(all_played)
}

/// The scenarios named, or all of them.
fn chosen(names: &[String]) -> Result<Vec<Scenario>, String> {
    let all = scenarios()?;
    if let Some(missing) = names.iter().find(|n| !all.iter().any(|s| &s.name == *n)) {
        return Err(format!("no scenario {missing:?} in guide/scenarios"));
    }
    Ok(all.into_iter().filter(|s| names.is_empty() || names.contains(&s.name)).collect())
}

/// `status <language>`: page by page, the French segments its translation lacks (with the
/// mark to put before their translation), its segments gone stale, its pages whose French is
/// gone (`pages::translation`, what the translations test holds); whether it is whole.
fn translation_status(language: &str) -> Result<bool, String> {
    use skraft_guide::segments::mark;
    if language == "fr" {
        return Err("French is the reference: status <a translated language>".into());
    }
    let mut whole = true;
    for page in skraft_guide::pages::translation(language)? {
        let name = &page.name;
        if page.is_clean() {
            println!("ok    guide/{language}/{name}");
            continue;
        }
        whole = false;
        println!("TODO  guide/{language}/{name}");
        if page.orphan {
            println!("  no French page of that name any more: to remove");
        }
        let st = &page.status;
        for s in &st.missing {
            println!("  to translate (guide/fr/{name}:{}):\n    {}\n    {}", s.line, mark(&s.hash), s.text.replace('\n', "\n    "));
        }
        for (h, s) in &st.stale {
            println!("  stale (line {}, its French {h} changed or went):\n    {}", s.line, s.text.replace('\n', "\n    "));
        }
        for s in &st.unmarked {
            println!("  no mark (line {}): {}", s.line, s.text.lines().next().unwrap_or_default());
        }
        if st.out_of_order {
            println!("  segments not in the French order");
        }
    }
    Ok(whole)
}

/// `labels <language>`: each word the French pages quote, its key(s) in the catalog and its
/// text in `language`; a word of no key, said.
fn labels_in(language: &str) -> Result<bool, String> {
    use std::collections::BTreeSet;
    let french = skraft_i18n::texts("fr");
    let theirs = skraft_i18n::texts(language);
    let (opening, closing) = skraft_guide::pages::quotes(language);
    let quoted: BTreeSet<String> = skraft_guide::pages::pages("fr")?
        .iter()
        .flat_map(|p| skraft_guide::pages::labels(&p.text, "fr").into_iter().map(|(_, l)| l))
        .collect();
    let mut all_found = true;
    for label in quoted {
        let keys: Vec<&String> = french.iter().filter(|(_, v)| **v == label).map(|(k, _)| k).collect();
        // The keys' texts there: one when they agree.
        let there: BTreeSet<&str> = keys.iter().filter_map(|k| theirs.get(*k)).map(String::as_str).collect();
        if there.is_empty() {
            all_found = false;
            println!("« {label} »  → no key of locales/{language}.yml");
        } else {
            println!(
                "« {label} »  → {}   ({})",
                there.iter().map(|t| format!("{opening}{t}{closing}")).collect::<Vec<_>>().join(" or "),
                keys.iter().map(|k| k.as_str()).collect::<Vec<_>>().join(", ")
            );
        }
    }
    Ok(all_found)
}
