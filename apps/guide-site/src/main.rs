//! The user guide as a web site (docs/guide.md#on-the-web): `skraft-guide-site <out>` writes
//! every page of `guide/<language>/` as HTML into `<out>/<language>/`, with a contents page per
//! language, the images beside them, and `<out>/index.html` choosing the reader's language.
//! `scripts/build-web.sh` writes it into `dist/web/guide/`: published with the web app, at
//! each version's tag, on try.skraft.app.
//!
//! The pages are the guide's Markdown as it is: a link to another page (`screen.md`) leads to
//! its HTML, an image keeps its path (`../images/<language>/…`), a translation's marks stay
//! HTML comments. The pages' order and parts are the guide's contents (`guide/README.md`, its
//! « Pages »): the contents page lists them by part, and a menu beside each page too.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use skraft_i18n::t;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [out] = args.as_slice() else {
        eprintln!("usage: skraft-guide-site <output folder>");
        return ExitCode::from(2);
    };
    match write_site(&guide_dir(), Path::new(out)) {
        Ok(count) => {
            println!("{count} pages written to {out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// The guide's folder, `guide/` at the repository's root.
fn guide_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../guide")
}

/// The site's own words in one language, from its catalog.
struct Words {
    title: String,
    contents: String,
    /// The home page's name in the menu.
    home: String,
    open_app: String,
    description: String,
    /// The footer's links: the source code, the licence.
    source: String,
    license: String,
    /// The language's name in itself (« Français »).
    name: String,
}

/// The words of each language, read once: the locale is set for each in turn (this program
/// does nothing else meanwhile), then put back.
fn words(languages: &[String]) -> Vec<(String, Words)> {
    let before = skraft_i18n::locale();
    let found = languages
        .iter()
        .map(|l| {
            skraft_i18n::set_locale(l);
            let w = Words {
                title: t!("guide_site.title"),
                contents: t!("guide_site.contents"),
                home: t!("guide_site.home"),
                open_app: t!("guide_site.open_app"),
                description: t!("guide_site.description"),
                source: t!("guide_site.source"),
                license: t!("guide_site.license"),
                name: skraft_i18n::locale_name(l),
            };
            (l.clone(), w)
        })
        .collect();
    skraft_i18n::set_locale(&before);
    found
}

/// The words of `language` among `all`.
fn of<'a>(all: &'a [(String, Words)], language: &str) -> &'a Words {
    &all.iter().find(|(l, _)| l == language).expect("a language of the guide").1
}

/// The languages of the guide: French, then the others, sorted.
fn languages(guide: &Path) -> Result<Vec<String>, String> {
    let mut found: Vec<String> = std::fs::read_dir(guide)
        .map_err(|e| format!("{}: {e}", guide.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|n| !["fr", "images", "scenarios"].contains(&n.as_str()))
        .collect();
    found.sort();
    found.insert(0, "fr".into());
    Ok(found)
}

/// A part of the contents (`guide/README.md`, a `###` or `####` heading of its « Pages »): its
/// words' catalog keys, joined by ›, and its pages' names.
#[derive(Debug)]
struct Part {
    /// 0 for a part, 1 for a part within the one before.
    depth: usize,
    /// Its words' catalog keys (`ribbon.tab.build`, `ribbon.group.draw`); none for the pages
    /// left out of the contents.
    keys: Vec<String>,
    pages: Vec<String>,
}

impl Part {
    /// Its words in the locale set.
    fn title(&self) -> String {
        self.keys.iter().map(|k| skraft_i18n::translate(k, &[])).collect::<Vec<_>>().join(" › ")
    }
}

/// The guide's contents: the parts of `guide/README.md`'s « Pages », each with its pages (links
/// to `fr/<name>.md`), then the pages it does not list, by name, in a part with no words.
fn parts(guide: &Path) -> Result<Vec<Part>, String> {
    let readme = std::fs::read_to_string(guide.join("README.md")).map_err(|e| format!("guide/README.md: {e}"))?;
    let pages = readme.split_once("\n## Pages\n").map_or("", |(_, p)| p);
    let french_text = skraft_i18n::texts("fr");
    let mut parts: Vec<Part> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for line in pages.lines() {
        if let Some((hashes, heading)) = line.split_once(' ').filter(|(h, _)| *h == "###" || *h == "####") {
            let (french, keys) = heading.split_once(" · ").ok_or_else(|| format!("guide/README.md: {line:?} gives no catalog keys"))?;
            let keys: Vec<String> = keys.split('`').skip(1).step_by(2).map(str::to_string).collect();
            // Its French, as the reader of guide/README.md sees it, is its keys'.
            let words: Vec<String> = keys
                .iter()
                .map(|k| french_text.get(k).map(|t| skraft_i18n::resolve("fr", t)))
                .collect::<Option<_>>()
                .ok_or_else(|| format!("guide/README.md: {line:?} names a key not in locales/fr.yml"))?;
            if words.join(" › ") != french {
                return Err(format!("guide/README.md: {line:?} says {french:?}, its keys {:?}", words.join(" › ")));
            }
            parts.push(Part { depth: hashes.len() - 3, keys, pages: Vec::new() });
            continue;
        }
        let mut rest = line;
        while let Some(i) = rest.find("](fr/") {
            let after = &rest[i + "](fr/".len()..];
            let Some(j) = after.find(".md)") else { break };
            let name = after[..j].to_string();
            if !seen.contains(&name) {
                let part = parts.last_mut().ok_or_else(|| format!("guide/README.md: the page {name} is in no part"))?;
                part.pages.push(name.clone());
                seen.push(name);
            }
            rest = &after[j..];
        }
    }
    let mut others: Vec<String> = std::fs::read_dir(guide.join("fr"))
        .map_err(|e| format!("guide/fr: {e}"))?
        .filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".md").map(str::to_string))
        .filter(|n| !seen.contains(n) && n != HOME)
        .collect();
    others.sort();
    if !others.is_empty() {
        parts.push(Part { depth: 0, keys: Vec::new(), pages: others });
    }
    Ok(parts)
}

/// The guide's home page (`guide/<language>/home.md`): the site's `index.html`, in no part.
const HOME: &str = "home";

/// The pages' names in the guide's order.
#[cfg(test)]
fn order(guide: &Path) -> Result<Vec<String>, String> {
    Ok(parts(guide)?.into_iter().flat_map(|p| p.pages).collect())
}

/// A page made HTML: its title (its first heading's text) and its body.
struct Page {
    title: String,
    body: String,
}

fn render(markdown: &str) -> Page {
    let mut title = String::new();
    let mut in_title = false;
    let events: Vec<Event> = Parser::new_ext(markdown, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH)
        .map(|event| match event {
            // A link to a page of the guide: to its HTML.
            Event::Start(Tag::Link { link_type, dest_url, title, id }) => {
                let dest_url = match dest_url.strip_suffix(".md") {
                    Some(page) if !dest_url.contains("://") => CowStr::from(format!("{page}.html")),
                    _ => dest_url,
                };
                Event::Start(Tag::Link { link_type, dest_url, title, id })
            }
            Event::Text(text) => Event::Text(CowStr::from(unbreakable(&text))),
            e => e,
        })
        .inspect(|event| match event {
            Event::Start(Tag::Heading { level: HeadingLevel::H1, .. }) if title.is_empty() => in_title = true,
            Event::End(TagEnd::Heading(HeadingLevel::H1)) => in_title = false,
            Event::Text(t) | Event::Code(t) if in_title => title.push_str(t),
            _ => {}
        })
        .collect();
    let events = with_ids(events);
    let mut body = String::new();
    html::push_html(&mut body, events.into_iter());
    let body = numbered(&body);
    Page { title, body }
}

/// French typography: the space after « and before » : ; ? ! made non-breaking, so that a line
/// never ends on « nor starts with a » or a colon.
fn unbreakable(text: &str) -> String {
    let mut out = text.replace("« ", "«\u{a0}");
    for mark in [" »", " :", " ;", " ?", " !"] {
        out = out.replace(mark, &format!("\u{a0}{}", &mark[1..]));
    }
    out
}

/// The guide's images are made at 2 pixels per point (docs/guide.md#images): each `<img>` of
/// `body` is given half its PNG's size, so that it shows at its points, sharp on a dense screen;
/// a clip, an animated PNG, at 1 pixel per point (docs/guide.md#clips): its own size. `page_dir`:
/// the folder its paths start from.
fn sized(body: &str, page_dir: &Path) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(i) = rest.find("<img src=\"") {
        let start = i + "<img src=\"".len();
        let Some(len) = rest[start..].find('"') else { break };
        let src = &rest[start..start + len];
        out.push_str(&rest[..start + len + 1]);
        if let Some((w, h, animated)) = png_size(&page_dir.join(src)) {
            let k = if animated { 1 } else { 2 };
            out.push_str(&format!(" width=\"{}\" height=\"{}\"", w.div_ceil(k), h.div_ceil(k)));
        }
        rest = &rest[start + len + 1..];
    }
    out.push_str(rest);
    out
}

/// A PNG's width and height, from its header, and whether it is animated: an `acTL` chunk before
/// its image data.
fn png_size(path: &Path) -> Option<(u32, u32, bool)> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let at = |i: usize| u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    let (mut i, mut animated) = (8, false);
    while i + 8 <= bytes.len() {
        match &bytes[i + 4..i + 8] {
            b"acTL" => animated = true,
            b"IDAT" => break,
            _ => {}
        }
        i += 12 + at(i) as usize;
    }
    Some((at(16), at(20), animated))
}

/// Each heading given an id from its words (`2-les-copies-restent-liées`), so that a link
/// leads to a section: an app's help, a page to another.
fn with_ids(mut events: Vec<Event<'_>>) -> Vec<Event<'_>> {
    let mut i = 0;
    while i < events.len() {
        if let Event::Start(Tag::Heading { id: None, .. }) = &events[i] {
            let mut words = String::new();
            for e in &events[i + 1..] {
                match e {
                    Event::End(TagEnd::Heading(_)) => break,
                    Event::Text(t) | Event::Code(t) => words.push_str(t),
                    _ => {}
                }
            }
            if let Event::Start(Tag::Heading { id, .. }) = &mut events[i] {
                *id = Some(CowStr::from(slug(&words)));
            }
        }
        i += 1;
    }
    events
}

/// A section's number (`<h2 …>3. Placer…`) in a box of its own, as the home page's
/// captions: `<h2 …><b>3</b> Placer…`.
fn numbered(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(i) = rest.find("<h2") {
        let Some(close) = rest[i..].find('>') else { break };
        let after = i + close + 1;
        out.push_str(&rest[..after]);
        rest = &rest[after..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty() && rest[digits.len()..].starts_with(". ") {
            out.push_str(&format!("<b>{digits}</b> "));
            rest = &rest[digits.len() + 2..];
        }
    }
    out.push_str(rest);
    out
}

/// Words as an id: lowercase, letters and digits kept, the rest a single `-`.
fn slug(words: &str) -> String {
    let mut out = String::new();
    for c in words.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// Text for HTML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The contents' parts with their words in `language` and their pages' titles there, as
/// `(part, its words, [(page, its title)])`: the pages it has.
type Contents<'a> = Vec<(&'a Part, String, Vec<(String, String)>)>;

/// The menu beside a page: the parts, their pages, `here` lit.
fn menu(contents: &Contents, label: &str, home: &str, here: &str) -> String {
    let mut out = format!("<nav class=\"menu\" aria-label=\"{}\">\n", escape(label));
    let lit = if here == HOME { r#" class="here" aria-current="page""# } else { "" };
    out.push_str(&format!("<ul class=\"home\">\n<li><a href=\"index.html\"{lit}>{}</a></li>\n</ul>\n", escape(home)));
    for (part, words, pages) in contents {
        if pages.is_empty() && part.keys.is_empty() {
            continue;
        }
        if !words.is_empty() {
            out.push_str(&format!("<p class=\"part depth{}\">{}</p>\n", part.depth, escape(words)));
        }
        if !pages.is_empty() {
            out.push_str("<ul>\n");
            for (name, title) in pages {
                let lit = if name == here { r#" class="here" aria-current="page""# } else { "" };
                out.push_str(&format!("<li><a href=\"{name}.html\"{lit}>{}</a></li>\n", escape(title)));
            }
            out.push_str("</ul>\n");
        }
    }
    out.push_str("</nav>\n");
    out
}

/// The contents page's body: the parts, each its pages, numbered from the first to the last.
fn contents_body(contents: &Contents, w: &Words) -> String {
    let mut out = format!("<h1>{}</h1>\n<h2>{}</h2>\n<div class=\"contents\">\n", escape(&w.title), escape(&w.contents));
    for (part, words, pages) in contents {
        if !words.is_empty() {
            let h = if part.depth == 0 { "h3" } else { "h4" };
            out.push_str(&format!("<{h}>{}</{h}>\n", escape(words)));
        }
        if !pages.is_empty() {
            out.push_str("<ul>\n");
            for (name, title) in pages {
                out.push_str(&format!("<li><a href=\"{name}.html\">{}</a></li>\n", escape(title)));
            }
            out.push_str("</ul>\n");
        }
    }
    out.push_str("</div>\n");
    out
}

/// A page of `language` around `body`: its header leads to the contents, to the same page in
/// the other languages (`page`, if it has a name), and to the app; `menu`, if any, beside it;
/// its footer to the home page (skraft.app), the source code and the licence.
fn document(language: &str, all: &[(String, Words)], page: Option<&str>, title: &str, body: &str, menu: Option<&str>) -> String {
    let w = of(all, language);
    let site = w.title.clone();
    let full_title = if title == site { site.clone() } else { format!("{title} · {site}") };
    let others: String = all
        .iter()
        .filter(|(l, _)| l != language)
        .map(|(l, other)| {
            let target = page.map_or("index.html".to_string(), |p| format!("{p}.html"));
            format!(r#"<a class="lang" href="../{l}/{target}" hreflang="{l}" lang="{l}">{}</a>"#, escape(&other.name))
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        r#"<!doctype html>
<html lang="{language}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="description" content="{description}">
<title>{full_title}</title>
<link rel="stylesheet" href="../guide.css">
<link rel="icon" href="../logo.svg" type="image/svg+xml">
</head>
<body>
<div class="sheet{wide}">
<header class="bar">
<a class="brand" href="index.html"><img src="../logo.svg" alt="" width="30" height="30"><span>{site}</span></a>
<nav>{others}<a class="try" href="../../">{open_app} <span aria-hidden="true">→</span></a></nav>
</header>
{layout}
<footer class="foot"><a href="{SITE}">skraft.app</a><a href="{REPOSITORY}">{source}</a><a href="{REPOSITORY}/blob/main/LICENSE">{license}</a></footer>
</div>
</body>
</html>
"#,
        description = escape(&w.description),
        full_title = escape(&full_title),
        wide = if menu.is_some() { " wide" } else { "" },
        site = escape(&site),
        open_app = escape(&w.open_app),
        source = escape(&w.source),
        license = escape(&w.license),
        layout = match menu {
            Some(menu) =>
                format!("<div class=\"with-menu\">\n<main tabindex=\"-1\">\n{body}</main>\n{menu}</div>\n<script>{MENU_SCRIPT}</script>"),
            None => format!("<main>\n{body}</main>"),
        },
    )
}

/// Skraft's home page: it sends the reader to their language.
const SITE: &str = "https://skraft.app/";
/// Skraft's source code.
const REPOSITORY: &str = "https://github.com/skraft-app/skraft";

/// The site into `out`; how many pages it has.
fn write_site(guide: &Path, out: &Path) -> Result<usize, String> {
    let write = |path: &Path, text: &str| {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
    };
    let languages = languages(guide)?;
    let all = words(&languages);
    let parts = parts(guide)?;
    let before = skraft_i18n::locale();
    let mut count = 0;
    for language in &languages {
        // Every page of the language first: the menu beside each lists them all.
        skraft_i18n::set_locale(language);
        let mut contents: Contents = Vec::new();
        let mut rendered: Vec<(String, Page)> = Vec::new();
        for part in &parts {
            let mut pages = Vec::new();
            for name in &part.pages {
                let source = guide.join(language).join(format!("{name}.md"));
                // A page not translated yet: not in that language's site.
                let Ok(markdown) = std::fs::read_to_string(&source) else { continue };
                let mut page = render(&markdown);
                page.body = sized(&page.body, &guide.join(language));
                pages.push((name.clone(), page.title.clone()));
                rendered.push((name.clone(), page));
            }
            contents.push((part, part.title(), pages));
        }
        skraft_i18n::set_locale(&before);
        let w = of(&all, language);
        for (name, page) in &rendered {
            let menu = menu(&contents, &w.contents, &w.home, name);
            write(
                &out.join(language).join(format!("{name}.html")),
                &document(language, &all, Some(name), &page.title, &page.body, Some(&menu)),
            )?;
            count += 1;
        }
        // The home page, with its menu; without one in this language, the contents alone.
        match std::fs::read_to_string(guide.join(language).join(format!("{HOME}.md"))) {
            Ok(markdown) => {
                let mut page = render(&markdown);
                page.body = sized(&page.body, &guide.join(language));
                let menu = menu(&contents, &w.contents, &w.home, HOME);
                write(&out.join(language).join("index.html"), &document(language, &all, None, &w.title, &page.body, Some(&menu)))?;
            }
            Err(_) => {
                let body = contents_body(&contents, w);
                write(&out.join(language).join("index.html"), &document(language, &all, None, &w.title, &body, None))?;
            }
        }
        copy_images(&guide.join("images").join(language), &out.join("images").join(language))?;
    }
    write(&out.join("guide.css"), STYLE)?;
    write(&out.join("logo.svg"), LOGO)?;
    // The home page's fonts (IBM Plex, OFL), with their license.
    for (name, bytes) in FONTS {
        let path = out.join("fonts").join(name);
        std::fs::create_dir_all(out.join("fonts")).map_err(|e| format!("{}: {e}", path.display()))?;
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    write(&out.join("index.html"), &chooser(&all))?;
    Ok(count)
}

fn copy_images(from: &Path, to: &Path) -> Result<(), String> {
    let Ok(entries) = std::fs::read_dir(from) else { return Ok(()) };
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.extension().is_some_and(|x| x == "png") {
            std::fs::copy(&path, to.join(entry.file_name())).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// `guide/index.html`: to the reader's language if the guide has it, else English, else
/// French; the links, without script.
fn chooser(all: &[(String, Words)]) -> String {
    let fallback = if all.iter().any(|(l, _)| l == "en") { "en" } else { "fr" };
    let languages = all.iter().map(|(l, _)| format!("\"{l}\"")).collect::<Vec<_>>().join(",");
    let links: String =
        all.iter().map(|(l, w)| format!(r#"<li><a href="{l}/" hreflang="{l}" lang="{l}">{}</a></li>"#, escape(&w.title))).collect();
    format!(
        r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Skraft</title>
<link rel="stylesheet" href="guide.css">
<script>
(function () {{
  var have = [{languages}];
  var asked = (navigator.languages || [navigator.language || ""]).map(function (l) {{ return l.slice(0, 2); }});
  var go = asked.find(function (l) {{ return have.indexOf(l) >= 0; }}) || "{fallback}";
  location.replace(go + "/");
}})();
</script>
</head>
<body>
<main><ul class="contents">{links}</ul></main>
</body>
</html>
"#
    )
}

/// The home page's fonts (skraft.app), served beside the pages.
const FONTS: [(&str, &[u8]); 3] = [
    ("IBMPlexSans-Variable.woff2", include_bytes!("../../../web/fonts/IBMPlexSans-Variable.woff2")),
    ("IBMPlexMono-Regular.woff2", include_bytes!("../../../web/fonts/IBMPlexMono-Regular.woff2")),
    ("OFL.txt", include_bytes!("../../../web/fonts/OFL.txt")),
];

/// On a page with its menu: the keys scroll the page (it has the focus), and the menu shows
/// the page lit, scrolled to it — not to its top again at each page.
const MENU_SCRIPT: &str = "(function () { var m = document.querySelector('.menu'), h = m && m.querySelector('.here'); \
if (h) { m.scrollTop = h.offsetTop - m.clientHeight / 3; } var p = document.querySelector('.with-menu main'); \
if (p && !location.hash) { p.focus({ preventScroll: true }); } })();";

/// The app's logo, the web's icon: in the header, leading back to the contents, and the tab's.
const LOGO: &str = include_str!("../../../web/favicon.svg");

/// The site's look: sober, readable, the images at the text's width; the header always there,
/// at the top.
const STYLE: &str = r#"@font-face {
  font-family: "IBM Plex Sans";
  src: url("fonts/IBMPlexSans-Variable.woff2") format("woff2");
  font-weight: 100 700;
  font-stretch: 75% 100%;
  font-display: swap;
}
@font-face {
  font-family: "IBM Plex Mono";
  src: url("fonts/IBMPlexMono-Regular.woff2") format("woff2");
  font-display: swap;
}

:root {
  color-scheme: light dark;
  --paper: #fbfaf6;
  --ink: #1f1c18;
  --soft: #6d655a;
  --rule: #1f1c18;
  --hair: #d8d1c6;
  --accent: #d95f00;
  --on-accent: #ffffff;
  --mono: "IBM Plex Mono", ui-monospace, Menlo, monospace;
}
@media (prefers-color-scheme: dark) {
  :root {
    --paper: #171614;
    --ink: #f2ede4;
    --soft: #a99f91;
    --rule: #f2ede4;
    --hair: #3d3831;
    --accent: #ff8a1f;
    --on-accent: #171614;
  }
}

* { box-sizing: border-box; }
html, body { margin: 0; }
body {
  background: var(--paper);
  color: var(--ink);
  font: 400 16px/1.5 "IBM Plex Sans", system-ui, -apple-system, "Segoe UI", sans-serif;
  -webkit-text-size-adjust: 100%;
}
a { color: inherit; text-underline-offset: 3px; }
a:hover { color: var(--accent); }
:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }

/* The bar: the sheet's top row, its rule under it; it stays at the top of the window while the
   page scrolls under it. */
.bar {
  position: sticky; top: 0; z-index: 1;
  display: flex; justify-content: space-between; align-items: stretch;
  border-bottom: 1.5px solid var(--rule);
  background: var(--paper);
}
.brand {
  display: flex; align-items: center; gap: 9px;
  padding: 9px 16px;
  font-size: 19px; font-weight: 600; letter-spacing: -.01em; text-decoration: none;
}
.brand img { display: block; width: 30px; height: 30px; }
.bar nav { display: flex; align-items: stretch; }
.bar nav a { display: flex; align-items: center; padding: 0 16px; border-left: 1px solid var(--rule);
  font-size: 14px; font-weight: 500; text-decoration: none; white-space: nowrap; }
.bar .lang { color: var(--soft); font: 12px/1 var(--mono); }
.bar .lang:hover { background: var(--ink); color: var(--paper); }
.bar .try { gap: 6px; background: var(--accent); color: var(--on-accent); font-weight: 600; }
.bar .try:hover { color: var(--on-accent); filter: brightness(.93); }

/* The footer: the sheet's bottom row, its rule above; the way out of the guide. */
.foot { display: flex; flex-wrap: wrap; border-top: 1.5px solid var(--rule); font: 12px/1 var(--mono); }
.foot a { padding: 11px 16px; border-right: 1px solid var(--rule); color: var(--soft); text-decoration: none; }
.foot a:hover { background: var(--ink); color: var(--paper); }

/* The page: a sheet, its frame and its hairline beside; the bar at its top, the text under. */
.sheet {
  max-width: 860px;
  margin: 24px auto 40px;
  border: 1.5px solid var(--rule);
  outline: 1px solid var(--hair);
  outline-offset: 5px;
}
.sheet main { padding: 26px 34px 34px; }
/* A page with its menu: the sheet as high as the window, its bar on top; the menu and the page
   beside it scroll each in its own column, the window not at all. */
.sheet.wide { max-width: 1140px; margin: 24px auto; height: calc(100vh - 48px); height: calc(100dvh - 48px); display: flex; flex-direction: column; }
.with-menu { flex: 1; min-height: 0; display: grid; grid-template-columns: 250px minmax(0, 1fr); }
.with-menu main { grid-column: 2; grid-row: 1; min-width: 0; overflow-y: auto; border-left: 1px solid var(--rule); }
.with-menu main:focus { outline: 0; }
/* Their scroll bars: a thin line in the theme's colours, not the system's bars (Windows, macOS
   set to show them always). ::-webkit-scrollbar in Chrome, Edge and Safari; scrollbar-* only in
   Firefox (-moz-appearance): set, it would make the others drop ::-webkit-scrollbar, and
   Firefox takes any ::-webkit- selector as known. */
@supports (-moz-appearance: none) {
  .with-menu main, .menu { scrollbar-width: thin; scrollbar-color: var(--hair) transparent; }
  .with-menu main:hover, .menu:hover { scrollbar-color: var(--soft) transparent; }
}
.with-menu main::-webkit-scrollbar, .menu::-webkit-scrollbar { width: 4px; }
.with-menu main::-webkit-scrollbar-track, .menu::-webkit-scrollbar-track { background: transparent; }
.with-menu main::-webkit-scrollbar-thumb, .menu::-webkit-scrollbar-thumb { background: var(--hair); border-radius: 2px; }
.with-menu main:hover::-webkit-scrollbar-thumb, .menu:hover::-webkit-scrollbar-thumb { background: var(--soft); }
.menu { grid-column: 1; grid-row: 1; position: relative; min-height: 0; overflow-y: auto; padding: 0 0 28px; font-size: 14px;
  scrollbar-gutter: stable; }
/* A part: a band across the menu, its rules above and under; a part within it: a hairline
   above its name. */
.menu .part { margin: 12px 8px 4px; padding: 0 8px; color: var(--soft); font: 11px/1.4 var(--mono); text-transform: uppercase; letter-spacing: .04em; }
.menu .part.depth0 { margin: 22px 8px 6px; padding: 7px 8px; border: 1px solid var(--rule);
  background: color-mix(in srgb, var(--hair) 45%, transparent); color: var(--ink); font-weight: 600; }
.menu .part.depth1 { padding-top: 8px; border-top: 1px solid var(--hair); }
.menu .part.depth0 + .part.depth1 { border-top: 0; padding-top: 0; }
.menu .part:first-child { margin-top: 12px; }
.menu ul { list-style: none; padding: 0; margin: 0; }
.menu ul.home { margin-top: 12px; }
.menu ul.home + .part { margin-top: 12px; }
.menu li { margin: 0; }
.menu a { display: block; margin: 0 8px; padding: 4px 8px; text-decoration: none; line-height: 1.35; }
.menu a:hover { background: var(--ink); color: var(--paper); }
.menu a.here { background: var(--accent); color: var(--on-accent); font-weight: 600; }
h1 { margin: 0 0 14px; font-size: 36px; font-weight: 600; line-height: 1.1; letter-spacing: -.01em; }
h2 { display: flex; align-items: baseline; gap: 9px; margin: 34px 0 10px; padding-top: 10px;
  border-top: 1px solid var(--rule); font-size: 21px; font-weight: 600; line-height: 1.25; }
h2 b { display: inline-grid; place-items: center; flex: none; width: 22px; height: 22px;
  border: 1px solid var(--rule); font: 12px/1 var(--mono); transform: translateY(-2px); }
p, ul, ol { margin: 0 0 12px; }
li { margin: 4px 0; }
ol li::marker { font: 13px var(--mono); color: var(--soft); }
strong { font-weight: 600; }

.sheet main img { display: block; max-width: 100%; height: auto; margin: 18px auto; border: 1px solid var(--rule); }
code { font: 0.88em var(--mono); padding: 0.05em 0.35em; border: 1px solid var(--hair); background: color-mix(in srgb, var(--hair) 25%, transparent); }
pre { padding: 12px 14px; border: 1px solid var(--rule); overflow-x: auto; }
pre code { padding: 0; border: 0; background: none; }

/* The contents: its parts, one row per page, numbered from the first page to the last. */
.contents { counter-reset: page; }
.contents h3 { margin: 28px 0 8px; font-size: 21px; font-weight: 600; }
.contents h4 { margin: 14px 0 6px; color: var(--soft); font: 12px/1.4 var(--mono); text-transform: uppercase; letter-spacing: .04em; }
.contents ul, ul.contents { list-style: none; padding: 0; margin-top: 6px; border: 1px solid var(--rule); }
.contents li, ul.contents li { counter-increment: page; margin: 0; border-top: 1px solid var(--hair); }
.contents li:first-child, ul.contents li:first-child { border-top: 0; }
.contents a, ul.contents a { display: flex; align-items: baseline; gap: 14px; padding: 10px 14px; font-size: 17px; text-decoration: none; }
.contents a::before, ul.contents a::before { content: counter(page); color: var(--soft); font: 12px/1 var(--mono); }
.contents a:hover, ul.contents a:hover { background: var(--ink); color: var(--paper); }
.contents a:hover::before, ul.contents a:hover::before { color: inherit; }
h1 + h2 { border-top: 0; color: var(--soft); font: 12px/1.5 var(--mono); margin: 18px 0 0; padding: 0; }

@media (max-width: 700px) {
  .brand { padding: 8px 12px; font-size: 16px; }
  .brand img { width: 26px; height: 26px; }
  .bar nav a { padding: 0 10px; font-size: 13px; }
  .foot a { padding: 11px 12px; }
  .sheet { margin: 14px 10px 24px; outline-offset: 4px; }
  .sheet main { padding: 18px 16px 22px; }
  /* The menu under the page. */
  .with-menu { display: block; }
  /* On a phone, the window scrolls: the menu under the page. */
  .sheet.wide { height: auto; display: block; margin: 14px 10px 24px; }
  .with-menu main { border-left: 0; overflow: visible; }
  .menu { overflow: visible; border-top: 1.5px solid var(--rule); }
  h1 { font-size: 28px; }
  h2 { font-size: 18px; }
}
@media (prefers-reduced-motion: reduce) { * { transition: none !important; } }
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_to_a_page_leads_to_its_html() {
        let page = render(
            "# Le principe\n\n[L'écran](screen.md) · [ailleurs](https://skraft.app/a.md)\n\n![x](../images/fr/a.png)\n<!-- src: 0123456789ab -->\n",
        );
        assert_eq!(page.title, "Le principe");
        assert!(page.body.contains(r#"href="screen.html""#), "{}", page.body);
        assert!(page.body.contains(r#"href="https://skraft.app/a.md""#));
        assert!(page.body.contains(r#"src="../images/fr/a.png""#));
        assert!(page.body.contains(r#"<h1 id="le-principe">"#), "{}", page.body);
        assert_eq!(unbreakable("« Vue », puis : 2 ; ok ?"), "«\u{a0}Vue\u{a0}», puis\u{a0}: 2\u{a0}; ok\u{a0}?");
        assert_eq!(slug("2. Les copies d'une pièce restent liées"), "2-les-copies-d-une-pièce-restent-liées");
        assert_eq!(numbered(r#"<h2 id="a">3. Placer</h2><h2>Assembler</h2>"#), r#"<h2 id="a"><b>3</b> Placer</h2><h2>Assembler</h2>"#);
    }

    #[test]
    fn the_guide_makes_its_site() {
        let out = std::env::temp_dir().join(format!("skraft-guide-site-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let guide = guide_dir();
        let count = write_site(&guide, &out).unwrap();
        let names = order(&guide).unwrap();
        assert!(count >= names.len(), "{count} pages for {names:?}");
        for language in languages(&guide).unwrap() {
            for name in &names {
                // A page not translated yet is not in that language's site (they lag between tags).
                if !guide.join(&language).join(format!("{name}.md")).is_file() {
                    assert!(!out.join(&language).join(format!("{name}.html")).exists(), "{language}/{name}: made from nothing");
                    continue;
                }
                let html = std::fs::read_to_string(out.join(&language).join(format!("{name}.html"))).unwrap();
                assert!(!html.contains(".md\""), "{language}/{name}: a link still to Markdown");
                // Its footer leads out of the guide: the home page, the source code.
                assert!(
                    html.contains(&format!(r#"<a href="{SITE}">"#)) && html.contains(&format!(r#"<a href="{REPOSITORY}">"#)),
                    "{language}/{name}: no footer"
                );
                // Every image it shows is there.
                for part in html.split("src=\"../images/").skip(1) {
                    let file = &part[..part.find('"').unwrap()];
                    assert!(out.join("images").join(file).is_file(), "{language}/{name}: {file} not copied");
                }
            }
            assert!(out.join(&language).join("index.html").is_file());
        }
        assert!(out.join("index.html").is_file() && out.join("guide.css").is_file() && out.join("logo.svg").is_file());
        assert!(out.join("fonts/IBMPlexSans-Variable.woff2").is_file() && out.join("fonts/OFL.txt").is_file());
        // The images at their points: half their pixels.
        let html = std::fs::read_to_string(out.join("fr/modelling.html")).unwrap();
        assert!(html.contains(r#"shelf-01-cuboid-tool.png" width="162" height="74""#), "{html}");
        // A clip, an animated PNG made at 1 pixel per point: its own size.
        let (w, h, animated) = png_size(&guide.join("images/fr/stretch-09-drag.png")).unwrap();
        assert!(animated);
        let html = std::fs::read_to_string(out.join("fr/stretch.html")).unwrap();
        assert!(html.contains(&format!(r#"stretch-09-drag.png" width="{w}" height="{h}""#)), "{html}");
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn the_contents_list_every_page() {
        let guide = guide_dir();
        let readme = std::fs::read_to_string(guide.join("README.md")).unwrap();
        for name in order(&guide).unwrap() {
            assert!(readme.contains(&format!("](fr/{name}.md)")), "guide/README.md: the page {name} is not in its « Pages »");
        }
    }
}
