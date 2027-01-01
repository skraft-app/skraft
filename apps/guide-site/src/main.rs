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
//!
//! Each language has its search index, `<language>/search.json`: every section of every page,
//! its words as plain text, which the field in the bar searches (docs/guide.md#search).

use std::path::Path;
use std::process::ExitCode;

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use skraft_guide_files::{CLIP_DENSITY, DENSITY, guide_dir};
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
    /// The search field's placeholder, and what it says when nothing matches.
    search: String,
    search_none: String,
    /// The button emptying the field, for a screen reader.
    search_clear: String,
}

/// The words of each language, read once.
fn words(languages: &[String]) -> Vec<(String, Words)> {
    languages
        .iter()
        .map(|l| {
            let w = skraft_i18n::in_locale(l, || Words {
                title: t!("guide_site.title"),
                contents: t!("guide_site.contents"),
                home: t!("guide_site.home"),
                open_app: t!("guide_site.open_app"),
                description: t!("guide_site.description"),
                source: t!("guide_site.source"),
                license: t!("guide_site.license"),
                name: skraft_i18n::locale_name(l),
                search: t!("guide_site.search"),
                search_none: t!("guide_site.search_none"),
                search_clear: t!("guide_site.search_clear"),
            });
            (l.clone(), w)
        })
        .collect()
}

/// The words of `language` among `all`.
fn of<'a>(all: &'a [(String, Words)], language: &str) -> &'a Words {
    &all.iter().find(|(l, _)| l == language).expect("a language of the guide").1
}

/// The languages of the guide: French, then the others, sorted.
fn languages(guide: &Path) -> Result<Vec<String>, String> {
    skraft_guide_files::languages(guide).map_err(|e| format!("{}: {e}", guide.display()))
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

/// A page made HTML: its title (its first heading's text), its body and its sections, for the
/// search index.
struct Page {
    title: String,
    body: String,
    sections: Vec<Section>,
}

/// A part of a page under a heading, up to the next one: what a search finds and leads to.
#[derive(Debug, PartialEq)]
struct Section {
    /// Its heading's words (`3. Placer les tablettes`).
    title: String,
    /// Its heading's id; empty for the page's title, the page's top.
    anchor: String,
    /// Its words as plain text, on one line: the images', the code's and the comments' left out.
    text: String,
}

fn render(markdown: &str) -> Page {
    let mut title = String::new();
    let mut in_title = false;
    let events: Vec<Event> = Parser::new_ext(markdown, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH)
        .map(|event| match event {
            // A link to a page of the guide, or to a section of it: to its HTML.
            Event::Start(Tag::Link { link_type, dest_url, title, id }) => {
                let (page, section) = dest_url.split_at(dest_url.find('#').unwrap_or(dest_url.len()));
                let dest_url = match page.strip_suffix(".md") {
                    Some(page) if !dest_url.contains("://") => CowStr::from(format!("{page}.html{section}")),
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
    let sections = sections(&events);
    let mut body = String::new();
    html::push_html(&mut body, events.into_iter());
    let body = scrollable_tables(&numbered(&body));
    Page { title, body, sections }
}

/// A page's sections, from its events once its headings have their ids: a heading starts one;
/// the first, the page's title, leads to the page's top.
fn sections(events: &[Event<'_>]) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let (mut in_heading, mut in_image) = (false, false);
    for event in events {
        match event {
            Event::Start(Tag::Heading { level, id, .. }) => {
                let anchor =
                    if *level == HeadingLevel::H1 && sections.is_empty() { String::new() } else { id.as_deref().unwrap_or("").to_string() };
                sections.push(Section { title: String::new(), anchor, text: String::new() });
                in_heading = true;
            }
            Event::End(TagEnd::Heading(_)) => in_heading = false,
            Event::Start(Tag::Image { .. }) => in_image = true,
            Event::End(TagEnd::Image) => in_image = false,
            Event::Text(t) | Event::Code(t) if !in_image => {
                let Some(s) = sections.last_mut() else { continue };
                if in_heading { s.title.push_str(t) } else { s.text.push_str(t) }
            }
            // A break, or the end of a block: the words apart.
            Event::SoftBreak
            | Event::HardBreak
            | Event::End(TagEnd::Paragraph | TagEnd::Item | TagEnd::TableCell | TagEnd::CodeBlock | TagEnd::BlockQuote(_)) => {
                if let Some(s) = sections.last_mut() {
                    s.text.push(' ');
                }
            }
            _ => {}
        }
    }
    for s in &mut sections {
        s.text = s.text.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    sections
}

/// The names of each key a page may name (`Maj`, `shift`, `⇧`), in every language of the guide:
/// a reader searches a key by any of them (docs/guide.md#search).
fn key_names(languages: &[String]) -> Vec<Vec<String>> {
    skraft_i18n::Key::ALL
        .iter()
        .map(|key| {
            let mut names: Vec<String> = languages.iter().flat_map(|l| skraft_i18n::in_locale(l, || key.names())).collect();
            names.sort();
            names.dedup();
            names
        })
        .collect()
}

/// A language's search index: `{"pages": {name: title}, "sections": [[page, title, anchor,
/// text]…], "keys": [[name…]…]}`, the pages in the contents' order, the home page as `index`.
fn search_index(rendered: &[(String, Page)], keys: &[Vec<String>]) -> String {
    let pages: serde_json::Map<String, serde_json::Value> =
        rendered.iter().map(|(name, page)| (name.clone(), page.title.clone().into())).collect();
    let sections: Vec<[&str; 4]> = rendered
        .iter()
        .flat_map(|(name, page)| page.sections.iter().map(move |s| [name.as_str(), s.title.as_str(), s.anchor.as_str(), s.text.as_str()]))
        .collect();
    serde_json::json!({ "pages": pages, "sections": sections, "keys": keys }).to_string()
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

/// The guide's images are made at [`DENSITY`] pixels per point (docs/guide.md#images): each
/// `<img>` of `body` is given its PNG's size divided by it, so that it shows at its points, sharp
/// on a dense screen; a clip, an animated PNG, at [`CLIP_DENSITY`] (docs/guide.md#clips).
/// `page_dir`: the folder its paths start from.
fn sized(body: &str, page_dir: &Path) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(i) = rest.find("<img src=\"") {
        let start = i + "<img src=\"".len();
        let Some(len) = rest[start..].find('"') else { break };
        let src = &rest[start..start + len];
        out.push_str(&rest[..start + len + 1]);
        if let Some((w, h, animated)) = png_size(&page_dir.join(src)) {
            let k = if animated { CLIP_DENSITY } else { DENSITY } as u32;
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

/// Each table in a box of its own, which scrolls sideways when the table is wider than the page (a
/// phone): the page never does.
fn scrollable_tables(body: &str) -> String {
    body.replace("<table>", "<div class=\"table\"><table>").replace("</table>", "</table></div>")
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

/// A heading's words as its id, as GitHub makes it, where the pages are read too, so that one
/// link leads to the section in both: lowercase, a space a `-`, the punctuation dropped.
fn slug(words: &str) -> String {
    words
        .chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| match c {
            c if c.is_whitespace() => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// Text for HTML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The contents' parts with their words in `language` and their pages' titles there, as
/// `(part, its words, [(page, its title)])`: the pages it has.
type Contents<'a> = Vec<(&'a Part, String, Vec<(String, String)>)>;

/// The pages of the menu beside a page: the parts, their pages, `here` lit.
fn menu(contents: &Contents, home: &str, here: &str) -> String {
    let mut out = String::new();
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
/// the other languages (`page`, if it has a name), by a list that opens, and to the app; `menu`, if any, beside it;
/// its footer to the home page (skraft.app), the source code and the licence.
fn document(language: &str, all: &[(String, Words)], page: Option<&str>, title: &str, body: &str, menu: Option<&str>) -> String {
    let w = of(all, language);
    let site = w.title.clone();
    let full_title = if title == site { site.clone() } else { format!("{title} · {site}") };
    let languages: String = all
        .iter()
        .map(|(l, other)| {
            let target = page.map_or("index.html".to_string(), |p| format!("{p}.html"));
            let here = if l == language { r#" aria-current="true""# } else { "" };
            format!(r#"<li><a href="../{l}/{target}" hreflang="{l}" lang="{l}"{here}>{}</a></li>"#, escape(&other.name))
        })
        .collect();
    let languages = format!(
        r#"<details class="langs"><summary><svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><circle cx="8" cy="8" r="6.5"/><ellipse cx="8" cy="8" rx="2.8" ry="6.5"/><path d="M1.5 8h13"/></svg>{}<svg class="chevron" viewBox="0 0 10 10" width="10" height="10" aria-hidden="true"><path d="M1.5 3.5 5 7l3.5-3.5"/></svg></summary><ul>{languages}</ul></details>"#,
        escape(&w.name)
    );
    let ways = format!(r#"{languages}<a class="try" href="../../">{} <span aria-hidden="true">→</span></a>"#, escape(&w.open_app));
    // On a phone, the bar's button opens the menu over the page, with the bar's links above its
    // pages: the bar has no room for them there.
    let menu = menu.map(|pages| {
        format!(
            "<nav class=\"menu\" id=\"menu\" aria-label=\"{}\">\n<div class=\"ways\">{ways}</div>\n<div class=\"pages\" tabindex=\"-1\">\n{pages}</div>\n</nav>\n",
            escape(&w.contents)
        )
    });
    let menu_button = if menu.is_some() {
        format!(
            r#"<button type="button" class="menu-button" aria-label="{}" aria-controls="menu" aria-expanded="false"><svg viewBox="0 0 16 16" width="18" height="18" aria-hidden="true"><path class="lines" d="M2 4h12M2 8h12M2 12h12"/><path class="cross" d="{CROSS}"/></svg></button>
"#,
            escape(&w.contents)
        )
    } else {
        String::new()
    };
    format!(
        r#"<!doctype html>
<html lang="{language}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="description" content="{description}">
<title>{full_title}</title>
<link rel="stylesheet" href="../guide.css?v={version}">
<link rel="icon" href="../logo.svg" type="image/svg+xml">
</head>
<body>
<div class="sheet{wide}">
<header class="bar">
{menu_button}<a class="brand" href="index.html" aria-label="{site}"><img src="../logo.svg" alt="" width="30" height="30"><span>{site}</span></a>
<div class="search" role="search"><svg class="loupe" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><circle cx="6.5" cy="6.5" r="5"/><path d="M10.2 10.2 15 15"/></svg><input type="search" placeholder="{search}" aria-label="{search}" autocomplete="off" spellcheck="false" data-none="{search_none}"><button type="button" class="clear" aria-label="{search_clear}" hidden><svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="{CROSS}"/></svg></button><div class="results" hidden></div></div>
<nav>{ways}</nav>
</header>
{layout}
<footer class="foot"><a href="{SITE}">skraft.app</a><a href="{REPOSITORY}">{source}</a><a href="{REPOSITORY}/blob/main/LICENSE">{license}</a></footer>
</div>
<script>{LANGUAGES_SCRIPT}{SEARCH_SCRIPT}</script>
</body>
</html>
"#,
        description = escape(&w.description),
        full_title = escape(&full_title),
        wide = if menu.is_some() { " wide" } else { "" },
        site = escape(&site),
        source = escape(&w.source),
        license = escape(&w.license),
        search = escape(&w.search),
        search_clear = escape(&w.search_clear),
        version = style_version(),
        search_none = escape(&w.search_none),
        layout = match menu {
            Some(menu) =>
                format!("<div class=\"with-menu\">\n<main tabindex=\"-1\">\n{body}</main>\n{menu}</div>\n<script>{MENU_SCRIPT}</script>"),
            None => format!("<main>\n{body}</main>"),
        },
    )
}

/// A cross, as a path in a 16 × 16 box: the button that empties the search, the one that closes
/// the menu.
const CROSS: &str = "M3.5 3.5 12.5 12.5M12.5 3.5 3.5 12.5";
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
    let keys = key_names(&languages);
    let mut count = 0;
    for language in &languages {
        // Every page of the language first: the menu beside each lists them all.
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
            contents.push((part, skraft_i18n::in_locale(language, || part.title()), pages));
        }
        let w = of(&all, language);
        for (name, page) in &rendered {
            let menu = menu(&contents, &w.home, name);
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
                let menu = menu(&contents, &w.home, HOME);
                write(&out.join(language).join("index.html"), &document(language, &all, None, &w.title, &page.body, Some(&menu)))?;
                // Searched first, as the menu shows it.
                rendered.insert(0, ("index".to_string(), page));
            }
            Err(_) => {
                let body = contents_body(&contents, w);
                write(&out.join(language).join("index.html"), &document(language, &all, None, &w.title, &body, None))?;
            }
        }
        write(&out.join(language).join("search.json"), &search_index(&rendered, &keys))?;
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
    let version = style_version();
    let links: String =
        all.iter().map(|(l, w)| format!(r#"<li><a href="{l}/" hreflang="{l}" lang="{l}">{}</a></li>"#, escape(&w.title))).collect();
    format!(
        r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Skraft</title>
<link rel="stylesheet" href="guide.css?v={version}">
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

/// The style sheet's version, from its contents (FNV-1a), in its links (`guide.css?v=…`): a
/// browser keeping a sheet in its cache takes the new one as soon as it changes, never an old
/// sheet under new pages.
fn style_version() -> String {
    let hash = STYLE.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{:08x}", hash >> 32)
}

/// The home page's fonts (skraft.app), served beside the pages.
const FONTS: [(&str, &[u8]); 3] = [
    ("IBMPlexSans-Variable.woff2", include_bytes!("../../../web/fonts/IBMPlexSans-Variable.woff2")),
    ("IBMPlexMono-Regular.woff2", include_bytes!("../../../web/fonts/IBMPlexMono-Regular.woff2")),
    ("OFL.txt", include_bytes!("../../../web/fonts/OFL.txt")),
];

/// On a page with its menu: the keys scroll the page (it has the focus), and the menu shows
/// the page lit, scrolled to it — not to its top again at each page. On a phone, the bar's button
/// opens the menu over the page; the button again, Esc or the search closes it.
const MENU_SCRIPT: &str = r#"(function () {
  var m = document.querySelector('.menu .pages'), h = m.querySelector('.here'), p = document.querySelector('.with-menu main');
  var button = document.querySelector('.menu-button'), root = document.documentElement;
  function reveal() { if (h) m.scrollTop = h.offsetTop - m.clientHeight / 3; }
  function open(on) {
    root.classList.toggle('menu-open', on); button.setAttribute('aria-expanded', on);
    if (on) { reveal(); m.focus({ preventScroll: true }); }
  }
  button.addEventListener('click', function () { open(!root.classList.contains('menu-open')); });
  document.querySelector('.search input').addEventListener('focus', function () { open(false); });
  document.addEventListener('keydown', function (e) {
    // The languages' list, open in the menu, closes first.
    if (e.key === 'Escape' && !document.querySelector('.menu .langs[open]') && root.classList.contains('menu-open')) { open(false); button.focus(); }
  });
  // Back to a page the browser kept as it was left: its menu closed.
  window.addEventListener('pageshow', function (e) { if (e.persisted) open(false); });
  reveal();
  if (!location.hash) p.focus({ preventScroll: true });
})();"#;

/// The languages' list (a `<details>`, which opens by itself): a click elsewhere or Esc closes it.
const LANGUAGES_SCRIPT: &str = r#"(function () {
  function close(but) { document.querySelectorAll('.langs[open]').forEach(function (d) { if (!d.contains(but)) d.open = false; }); }
  document.addEventListener('click', function (e) { close(e.target); });
  document.addEventListener('keydown', function (e) {
    var d = e.key === 'Escape' && document.querySelector('.langs[open]');
    if (d) { close(null); d.querySelector('summary').focus(); }
  });
  window.addEventListener('pageshow', function (e) { if (e.persisted) close(null); });
})();
"#;

/// The search field in the bar (docs/guide.md#search): the language's index read at its first
/// focus; each word typed matches the start of a word, case and accents aside, a key's name any
/// of its names (`shift`: `Maj`, `⇧`); the sections where they all are, ranked by where they are
/// (the section's title, the page's, its text), how often and how close together, the words lit
/// in their text. `/` brings the field, ↑ ↓ choose, Enter opens, Esc closes. A result's link
/// carries the words (`?q=`): the page it opens lights them, until Esc.
const SEARCH_SCRIPT: &str = r##"(function () {
  var box = document.querySelector('.search'); if (!box) return;
  var input = box.querySelector('input'), list = box.querySelector('.results'), clear = box.querySelector('.clear');
  var index = null, keys = [], loading = false, found = [], picked = 0, MAX = 12;
  var marks = /[\u0300-\u036f]/g, B = '(?<![\\p{L}\\p{N}])', A = '(?![\\p{L}\\p{N}])';
  // Folded as the app's searches fold (crates/tools/src/search.rs, `fold`): lowercase, the
  // accents off, the ligatures spelt out (œ → oe). With, for each unit of the folded text, where
  // its letter starts and ends in the text: a word found there is lit in the text.
  var LIGATURES = { 'æ': 'ae', 'œ': 'oe', 'ß': 'ss' };
  function folded(text) {
    var out = '', from = [], to = [], i = 0;
    for (var c of text) {
      var l = c.toLowerCase(), f = LIGATURES[l] || l.normalize('NFD').replace(marks, '');
      if (!f.length) f = c;
      out += f;
      for (var k = 0; k < f.length; k++) { from.push(i); to.push(i + c.length); }
      i += c.length;
    }
    return { s: out, from: from, to: to };
  }
  function fold(text) { return folded(text).s; }
  // Where a match of the folded text stands in the text.
  function place(f, m) { return [f.from[m.index], f.to[m.index + m[0].length - 1]]; }
  function esc(t) { return t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }
  function re(t) { return t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'); }
  function load(then) {
    if (index || loading) return; loading = true;
    fetch('search.json').then(function (r) { return r.json(); }).then(function (d) {
      keys = (d.keys || []).map(function (g) { return g.map(fold); });
      index = d.sections.map(function (s) {
        var page = d.pages[s[0]] || '';
        var x = folded(s[3]);
        return { page: s[0], pageTitle: page, title: s[1], anchor: s[2], text: s[3], fp: fold(page), ft: fold(s[1]), fx: x.s, x: x };
      });
      (then || run)();
    }).catch(function () { loading = false; });
  }
  // The words typed, and the keys' symbols (⇧, ⌘) each a word.
  function words(q) { return fold(q).match(/[\p{L}\p{N}]+|\p{So}/gu) || []; }
  // A word's pattern: the start of a word; a key's name, any of the key's names, whole (a
  // symbol may touch a letter: ⇧⌘Z).
  function pattern(w) {
    var alts = [re(w)];
    keys.forEach(function (g) {
      if (g.some(function (n) { return n === w || (w.length >= 3 && n.indexOf(w) === 0); }))
        g.forEach(function (n) { if (n !== w) alts.push(re(n) + (/[\p{L}\p{N}]$/u.test(n) ? A : '')); });
    });
    return B + '(?:' + alts.join('|') + ')';
  }
  function positions(r, text) {
    var out = [], m; r.lastIndex = 0;
    while ((m = r.exec(text)) && out.length < 50) { out.push(m.index); r.lastIndex = m.index + Math.max(1, m[0].length); }
    return out;
  }
  // The smallest stretch of text holding every word: from each place of the first, the farthest
  // of the others' nearest places.
  function span(all) {
    var best = Infinity;
    all[0].forEach(function (p) {
      var far = 0;
      for (var i = 1; i < all.length; i++) far = Math.max(far, Math.min.apply(null, all[i].map(function (q) { return Math.abs(q - p); })));
      best = Math.min(best, far);
    });
    return best;
  }
  function search(ws) {
    var pats = ws.map(function (w) { return new RegExp(pattern(w), 'gu'); }), out = [];
    index.forEach(function (s, i) {
      var score = 0, all = [];
      for (var r of pats) {
        r.lastIndex = 0; var t = r.test(s.ft); r.lastIndex = 0; var p = r.test(s.fp);
        var at = positions(r, s.fx);
        if (!t && !p && !at.length) return;
        score += (t ? 8 : 0) + (p ? (s.anchor ? 2 : 6) : 0) + (at.length ? 1 + 0.25 * Math.min(at.length - 1, 4) : 0);
        if (at.length) all.push(at);
      }
      if (all.length > 1 && all.length === pats.length) { var d = span(all); score += d < 60 ? 3 : d < 200 ? 1.5 : 0; }
      out.push({ s: s, score: score, i: i });
    });
    out.sort(function (a, b) { return b.score - a.score || a.i - b.i; });
    return out.slice(0, MAX).map(function (o) { return o.s; });
  }
  // Around the first word found in the text, the words lit.
  function excerpt(s, ws) {
    var lit = new RegExp(ws.map(pattern).join('|'), 'gu');
    var hit = s.fx.search(lit), first = hit < 0 ? 0 : s.x.from[hit];
    var from = Math.max(0, first - 50), to = Math.min(s.text.length, from + 170);
    if (from > 0) { var sp = s.text.indexOf(' ', from); if (sp >= 0 && sp < first) from = sp + 1; }
    if (to < s.text.length) { var e = s.text.lastIndexOf(' ', to); if (e > first) to = e; }
    var out = '', at = from, m;
    while ((m = lit.exec(s.fx))) {
      if (!m[0].length) { lit.lastIndex++; continue; }
      var p = place(s.x, m);
      if (p[0] >= to) break;
      if (p[0] < at) continue;
      out += esc(s.text.slice(at, p[0])) + '<mark>' + esc(s.text.slice(p[0], p[1])) + '</mark>';
      at = p[1];
    }
    out += esc(s.text.slice(at, to));
    return (from > 0 ? '… ' : '') + out + (to < s.text.length ? ' …' : '');
  }
  function show() {
    list.querySelectorAll('a').forEach(function (a, i) { a.classList.toggle('picked', i === picked); if (i === picked) a.scrollIntoView({ block: 'nearest' }); });
  }
  // The cross, while the field holds something.
  function sync() { clear.hidden = !input.value; }
  function run() {
    sync();
    var q = input.value.trim();
    if (!q) { list.hidden = true; list.innerHTML = ''; return; }
    if (!index) { load(); return; }
    var ws = words(q); found = ws.length ? search(ws) : []; picked = 0;
    list.innerHTML = found.length ? found.map(function (s) {
      var href = (s.page === 'index' ? 'index.html' : s.page + '.html') + '?q=' + encodeURIComponent(q) + (s.anchor ? '#' + s.anchor : '');
      var head = s.anchor ? '<span class="where">' + esc(s.pageTitle) + '</span><strong>' + esc(s.title) + '</strong>' : '<strong>' + esc(s.pageTitle) + '</strong>';
      return '<a href="' + esc(href) + '">' + head + '<span class="ex">' + excerpt(s, ws) + '</span></a>';
    }).join('') : '<p class="none">' + esc(input.dataset.none) + '</p>';
    list.hidden = false; show();
  }
  function close() { list.hidden = true; }
  // Arrived from a result (`?q=`): the words lit in the page, the field holding them; the
  // page scrolled to the first, in the section the link leads to. Esc puts the page back.
  var asked = new URLSearchParams(location.search).get('q'), main = document.querySelector('main');
  function light() {
    var ws = words(asked); if (!ws.length || !main) return;
    var lit = new RegExp(ws.map(pattern).join('|'), 'gu'), nodes = [], n;
    var walk = document.createTreeWalker(main, NodeFilter.SHOW_TEXT);
    while ((n = walk.nextNode())) nodes.push(n);
    nodes.forEach(function (node) {
      var text = node.nodeValue, f = folded(text), parts = [], at = 0, m;
      lit.lastIndex = 0;
      while ((m = lit.exec(f.s))) {
        if (!m[0].length) { lit.lastIndex++; continue; }
        var p = place(f, m);
        if (p[0] < at) continue;
        if (p[0] > at) parts.push(document.createTextNode(text.slice(at, p[0])));
        var mark = document.createElement('mark'); mark.className = 'hit';
        mark.textContent = text.slice(p[0], p[1]); parts.push(mark);
        at = p[1];
      }
      if (!parts.length) return;
      if (at < text.length) parts.push(document.createTextNode(text.slice(at)));
      node.replaceWith.apply(node, parts);
    });
    // The first lit in the section the link leads to, else in the page.
    var section = location.hash && document.getElementById(decodeURIComponent(location.hash.slice(1)));
    var first = [].find.call(main.querySelectorAll('mark.hit'), function (m) {
      return !section || section.compareDocumentPosition(m) & Node.DOCUMENT_POSITION_FOLLOWING;
    });
    if (first) requestAnimationFrame(function () { first.scrollIntoView({ block: 'center' }); });
  }
  function unlight() {
    main.querySelectorAll('mark.hit').forEach(function (m) { var p = m.parentNode; m.replaceWith(m.textContent); p.normalize(); });
    var url = new URL(location.href); url.searchParams.delete('q'); history.replaceState(null, '', url);
    asked = null;
  }
  if (asked) { input.value = asked; sync(); load(light); }
  clear.addEventListener('click', function () { input.value = ''; run(); if (asked) unlight(); input.focus(); });
  input.addEventListener('focus', function () { load(); if (input.value.trim()) run(); });
  input.addEventListener('input', run);
  input.addEventListener('keydown', function (e) {
    var n = list.querySelectorAll('a').length;
    if (e.key === 'ArrowDown' && n) { picked = (picked + 1) % n; show(); e.preventDefault(); }
    else if (e.key === 'ArrowUp' && n) { picked = (picked + n - 1) % n; show(); e.preventDefault(); }
    else if (e.key === 'Enter' && n) { list.querySelectorAll('a')[picked].click(); e.preventDefault(); }
    else if (e.key === 'Escape') { if (!list.hidden) close(); else { input.value = ''; sync(); input.blur(); if (asked) unlight(); } e.preventDefault(); }
  });
  list.addEventListener('click', function (e) { if (e.target.closest('a')) { close(); input.blur(); } });
  document.addEventListener('mousedown', function (e) { if (!box.contains(e.target)) close(); });
  document.addEventListener('keydown', function (e) {
    var t = e.target.tagName;
    if (e.key === '/' && t !== 'INPUT' && t !== 'TEXTAREA' && !e.metaKey && !e.ctrlKey && !e.altKey) { input.focus(); input.select(); e.preventDefault(); }
    else if (e.key === 'Escape' && t !== 'INPUT' && asked) { unlight(); input.value = ''; sync(); }
  });
})();"##;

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
  --menu: 250px;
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
/* Above the menu, as wide as it: the rule after it goes on down between the menu and the page. */
.wide .brand { flex: none; width: var(--menu); }
.bar nav { display: flex; align-items: stretch; }
.bar .try { display: flex; align-items: center; padding: 0 16px; border-left: 1px solid var(--rule);
  font-size: 14px; font-weight: 500; text-decoration: none; white-space: nowrap; }
/* The languages: the page's, a list of them all under it, however many. */
.langs { position: relative; border-left: 1px solid var(--rule); }
.langs summary { display: flex; align-items: center; justify-content: center; gap: 8px; height: 100%; padding: 0 14px;
  color: var(--soft); font: 12px/1 var(--mono); white-space: nowrap; list-style: none; cursor: pointer; }
.langs summary::-webkit-details-marker { display: none; }
.langs summary:hover, .langs[open] summary { color: var(--ink); }
.langs summary:focus-visible { outline-offset: -4px; }
.langs svg { flex: none; fill: none; stroke: currentColor; stroke-width: 1.3; stroke-linecap: round; stroke-linejoin: round; }
.langs[open] .chevron { transform: rotate(180deg); }
.langs ul { position: absolute; z-index: 1; top: 100%; right: -1px; min-width: calc(100% + 2px); max-height: min(60vh, 420px); overflow-y: auto;
  margin: 0; padding: 0; list-style: none; border: 1px solid var(--rule); background: var(--paper); box-shadow: 0 10px 24px rgb(0 0 0 / .14); }
.langs li { margin: 0; border-top: 1px solid var(--hair); }
.langs li:first-child { border-top: 0; }
.langs li a { display: block; margin: 0; padding: 10px 14px; font-size: 14px; line-height: 1.35; text-decoration: none; white-space: nowrap; }
.langs li a:hover { background: var(--ink); color: var(--paper); }
.langs li a[aria-current] { box-shadow: inset 3px 0 var(--accent); font-weight: 600; }
.bar .try, .menu .ways .try { gap: 6px; background: var(--accent); color: var(--on-accent); font-weight: 600; }
.bar .try:hover, .menu .ways .try:hover { color: var(--on-accent); filter: brightness(.93); }

/* The menu's button and the bar's links in the menu: on a phone only. */
.menu-button, .menu .ways { display: none; }

/* The search: the bar's cell between the logo and the links, the field filling it, a magnifier
   at its start; its results under the bar, across it. */
.search { flex: 1; display: flex; align-items: stretch; min-width: 0; border-left: 1px solid var(--rule); }
.search:focus-within { box-shadow: inset 0 0 0 2px var(--accent); }
/* Its icons, the magnifier and the cross emptying it: lines in the text's soft colour. */
.search svg { flex: none; fill: none; stroke: var(--soft); stroke-width: 1.6; stroke-linecap: round; }
.search .loupe { align-self: center; margin-left: 16px; }
.search:focus-within .loupe { stroke: var(--accent); }
.search .clear { display: flex; align-items: center; padding: 0 16px; border: 0; background: none; cursor: pointer; }
.search .clear[hidden] { display: none; }
.search .clear:hover svg { stroke: var(--ink); }
.search .clear:focus-visible { outline-offset: -4px; }
/* The browser's own cross, replaced by the one above. */
.search input::-webkit-search-cancel-button { -webkit-appearance: none; appearance: none; display: none; }
.search input { flex: 1; min-width: 0; text-overflow: ellipsis; margin: 0; padding: 0 16px 0 10px; border: 0; border-radius: 0;
  background: transparent; color: var(--ink); font: 15px/1.2 "IBM Plex Sans", system-ui, sans-serif; -webkit-appearance: none; appearance: none; }
.search input::placeholder { color: var(--soft); }
.search input:focus, .search input:focus-visible { outline: 0; }
.search .results { position: absolute; left: 0; right: 0; top: calc(100% + 1.5px); max-height: min(70vh, 560px); overflow-y: auto;
  background: var(--paper); border-bottom: 1.5px solid var(--rule); box-shadow: 0 10px 24px rgb(0 0 0 / .14); }
.search .results a { display: block; padding: 9px 18px; border-top: 1px solid var(--hair); text-decoration: none; }
.search .results a:first-child { border-top: 0; }
.search .results a.picked, .search .results a:hover { background: color-mix(in srgb, var(--hair) 45%, transparent); color: inherit; }
.search .results a.picked { box-shadow: inset 3px 0 var(--accent); }
.search .where { display: block; color: var(--soft); font: 11px/1.4 var(--mono); text-transform: uppercase; letter-spacing: .04em; }
.search strong { display: block; font-size: 15px; }
.search .ex { display: block; margin-top: 2px; color: var(--soft); font-size: 13px; line-height: 1.45; }
.search mark { background: color-mix(in srgb, var(--accent) 28%, transparent); color: var(--ink); }
main mark.hit { background: color-mix(in srgb, var(--accent) 28%, transparent); color: inherit; border-radius: 2px; }
.search .none { margin: 0; padding: 12px 18px; color: var(--soft); font-size: 14px; }

/* The footer: the sheet's bottom row, its rule above; the way out of the guide. */
.foot { display: flex; flex-wrap: wrap; justify-content: flex-end; border-top: 1.5px solid var(--rule); font: 12px/1 var(--mono); }
.foot a { padding: 11px 16px; border-left: 1px solid var(--rule); color: var(--soft); text-decoration: none; }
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
.with-menu { flex: 1; min-height: 0; display: grid; grid-template-columns: var(--menu) minmax(0, 1fr); }
.with-menu main { grid-column: 2; grid-row: 1; min-width: 0; overflow-y: auto; border-left: 1px solid var(--rule); }
.with-menu main:focus { outline: 0; }
/* Their scroll bars: a thin line in the theme's colours, not the system's bars (Windows, macOS
   set to show them always). ::-webkit-scrollbar in Chrome, Edge and Safari; scrollbar-* only in
   Firefox (-moz-appearance): set, it would make the others drop ::-webkit-scrollbar, and
   Firefox takes any ::-webkit- selector as known. */
@supports (-moz-appearance: none) {
  .with-menu main, .pages { scrollbar-width: thin; scrollbar-color: var(--hair) transparent; }
  .with-menu main:hover, .pages:hover { scrollbar-color: var(--soft) transparent; }
}
.with-menu main::-webkit-scrollbar, .pages::-webkit-scrollbar { width: 4px; }
.with-menu main::-webkit-scrollbar-track, .pages::-webkit-scrollbar-track { background: transparent; }
.with-menu main::-webkit-scrollbar-thumb, .pages::-webkit-scrollbar-thumb { background: var(--hair); border-radius: 2px; }
.with-menu main:hover::-webkit-scrollbar-thumb, .pages:hover::-webkit-scrollbar-thumb { background: var(--soft); }
.menu { grid-column: 1; grid-row: 1; display: flex; flex-direction: column; min-height: 0; font-size: 14px; }
.menu .pages { flex: 1; position: relative; min-height: 0; overflow-y: auto; padding: 0 0 28px; scrollbar-gutter: stable; }
.menu .pages:focus { outline: 0; }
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
/* A long path goes to the next line; in a table, it would squeeze its column instead. */
code { overflow-wrap: anywhere; }
td code { overflow-wrap: normal; white-space: nowrap; }
.table { margin: 0 0 16px; overflow-x: auto; }
table { width: 100%; border-collapse: collapse; }
th, td { padding: 6px 14px 6px 0; border-bottom: 1px solid var(--hair); text-align: left; vertical-align: top; }
th { border-bottom-color: var(--rule); font-weight: 600; }
th:last-child, td:last-child { padding-right: 0; }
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

/* No room for the sheet's margin on its sides (its width and 24px each): it fills the window,
   without its frame, above and below too. */
@media (max-width: 907px) { .sheet { max-width: none; margin: 0; border: 0; outline: 0; } }
@media (max-width: 1187px) {
  .sheet.wide { max-width: none; height: 100vh; height: 100dvh; margin: 0; border: 0; outline: 0; }
}
/* A phone: the window scrolls, not the page and its menu. */
@media (max-width: 700px) {
  html { scroll-padding-top: 62px; }
  .sheet.wide { display: block; height: auto; }
  .sheet main { padding: 20px 16px 24px; }
  /* The bar on one row: the menu's button, the logo, the search. */
  .bar { z-index: 2; height: 50px; }
  .brand, .wide .brand { flex: none; width: auto; padding: 0 12px; }
  .wide .brand span, .wide .bar nav { display: none; }
  .menu-button { display: grid; place-items: center; flex: none; width: 50px; padding: 0;
    border: 0; border-right: 1px solid var(--rule); background: none; color: var(--ink); cursor: pointer; }
  .menu-button:focus-visible { outline-offset: -4px; }
  .menu-button svg { fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; }
  .menu-button .cross, .menu-open .menu-button .lines { display: none; }
  .menu-open .menu-button .cross { display: inline; }
  .search .loupe { margin-left: 12px; }
  /* 16px: under it, Safari on iOS zooms the page in when the field takes the focus. */
  .search input { font-size: 16px; }
  .bar .try { padding: 0 10px; font-size: 13px; }
  .foot a { padding: 14px 9px; }
  /* The menu over the page, under the bar, its first row the links the bar leaves out, above
     the pages, which scroll alone. */
  .with-menu { display: block; }
  .with-menu main { border-left: 0; overflow: visible; }
  .menu { display: none; position: fixed; z-index: 1; inset: 50px 0 0; background: var(--paper); font-size: 16px; }
  .menu .pages { overscroll-behavior: contain; }
  .menu-open, .menu-open body { overflow: hidden; }
  .menu-open .menu { display: flex; }
  .menu a { padding: 9px 8px; }
  .menu .ways { position: relative; z-index: 1; display: flex; flex: none; border-bottom: 1px solid var(--rule); }
  .menu .langs, .menu .ways .try { flex: 1 1 0; height: 46px; }
  .menu .langs { border-left: 0; }
  .menu .langs summary { font-size: 13px; }
  .menu .langs ul { left: 0; right: 0; border-left: 0; }
  .menu .langs li a { padding: 12px 14px; font-size: 16px; }
  .menu .ways .try { display: flex; align-items: center; justify-content: center; margin: 0; padding: 0 8px;
    font-size: 14px; white-space: nowrap; }
  h1 { font-size: 28px; }
  h2 { font-size: 18px; }
  .table { font-size: 14px; line-height: 1.4; }
  th, td { padding-right: 10px; hyphens: auto; -webkit-hyphens: auto; hyphenate-limit-chars: 8 3 3; }
  td code { white-space: normal; hyphens: none; -webkit-hyphens: none; }
}
/* Without scripts, no button opens the menu: it stays under the page. */
@media (max-width: 700px) and (scripting: none) {
  .menu-button { display: none; }
  .menu { display: block; position: static; border-top: 1.5px solid var(--rule); }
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
        // To a section of another page, or of its own.
        let links = render("# Vue\n\n[a](view.md#le-menu) [b](#le-menu) [c](https://skraft.app/a.md#b)\n");
        for href in ["view.html#le-menu", "#le-menu", "https://skraft.app/a.md#b"] {
            assert!(links.body.contains(&format!(r#"href="{href}""#)), "{href}: {}", links.body);
        }
        assert!(page.body.contains(r#"src="../images/fr/a.png""#));
        assert!(page.body.contains(r#"<h1 id="le-principe">"#), "{}", page.body);
        assert_eq!(unbreakable("« Vue », puis : 2 ; ok ?"), "«\u{a0}Vue\u{a0}», puis\u{a0}: 2\u{a0}; ok\u{a0}?");
        assert_eq!(slug("2. Les copies d'une pièce restent liées"), "2-les-copies-dune-pièce-restent-liées");
        assert_eq!(slug("Où\u{a0}: l'avant-corps"), "où--lavant-corps");
        assert_eq!(numbered(r#"<h2 id="a">3. Placer</h2><h2>Assembler</h2>"#), r#"<h2 id="a"><b>3</b> Placer</h2><h2>Assembler</h2>"#);
    }

    #[test]
    fn a_page_has_its_sections() {
        let page = render(
            "# Le principe\n\nUne pièce,\nun solide.\n\n![une image](../images/fr/a.png)\n<!-- src: 0123456789ab -->\n\n## 2. Taper `600`\n\n- un\n- deux\n\n| a | b |\n|---|---|\n| c | d |\n",
        );
        assert_eq!(
            page.sections,
            [
                Section { title: "Le principe".into(), anchor: String::new(), text: "Une pièce, un solide.".into() },
                Section { title: "2. Taper 600".into(), anchor: "2-taper-600".into(), text: "un deux a b c d".into() },
            ]
        );
    }

    /// A link's `%C3%A8` back to its letters.
    fn unescaped(link: &str) -> String {
        let mut bytes = Vec::new();
        let mut rest = link.as_bytes();
        while let [first, tail @ ..] = rest {
            match (first, tail) {
                (b'%', [a, b, after @ ..]) => {
                    let hex = [*a, *b];
                    bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).unwrap(), 16).unwrap());
                    rest = after;
                }
                _ => {
                    bytes.push(*first);
                    rest = tail;
                }
            }
        }
        String::from_utf8(bytes).unwrap()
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
                // Every link inside the guide leads to a page made, and to a heading it has.
                let written = html.split("<script").map(|part| part.split_once("</script>").map_or(part, |(_, after)| after));
                for link in written.flat_map(|part| part.split("href=\"").skip(1)).map(|part| &part[..part.find('"').unwrap()]) {
                    let (page, anchor) = link.split_once('#').unwrap_or((link, ""));
                    if page.contains('/') || page.contains(".css") || page.contains(".svg") {
                        continue;
                    }
                    let to = if page.is_empty() { format!("{name}.html") } else { page.to_string() };
                    let to = std::fs::read_to_string(out.join(&language).join(&to))
                        .unwrap_or_else(|_| panic!("{language}/{name}: {link} leads to no page"));
                    // The Markdown writer percent-encodes what a link holds beyond ASCII.
                    let anchor = unescaped(anchor);
                    assert!(
                        anchor.is_empty() || to.contains(&format!(r#" id="{anchor}""#)),
                        "{language}/{name}: {link} leads to no heading"
                    );
                }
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
        // The style sheet linked with its version.
        let html = std::fs::read_to_string(out.join("fr/cuboid.html")).unwrap();
        assert!(html.contains(&format!("guide.css?v={}", style_version())), "{html}");
        // On a phone: the menu opened by the bar's button, the bar's links in it, a wide table in
        // its own box.
        assert!(html.contains(r#"aria-controls="menu""#) && html.contains(r#"id="menu""#), "{html}");
        assert!(html.contains(r#"<div class="ways"><details class="langs">"#), "{html}");
        assert!(html.contains(r#"<div class="table"><table>"#) && html.contains("</table></div>"), "{html}");
        // The search index: every section leads to a heading of its page, its words there.
        for language in languages(&guide).unwrap() {
            let index: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(out.join(&language).join("search.json")).unwrap()).unwrap();
            let sections = index["sections"].as_array().unwrap();
            assert!(sections.len() > 100, "{language}: {} sections", sections.len());
            for s in sections {
                let [page, title, anchor, text] = [0, 1, 2, 3].map(|i| s[i].as_str().unwrap());
                let html = std::fs::read_to_string(out.join(&language).join(format!("{page}.html"))).unwrap();
                assert!(index["pages"][page].is_string(), "{language}/{page}: not in the pages");
                assert!(!title.is_empty(), "{language}/{page}#{anchor}: no title");
                assert!(anchor.is_empty() || html.contains(&format!(r#" id="{anchor}""#)), "{language}/{page}: no heading #{anchor}");
                assert!(!text.contains("<!--") && !text.contains("  "), "{language}/{page}#{anchor}: {text}");
            }
            // A key by its names in every language: Shift in French too.
            let keys = index["keys"].as_array().unwrap();
            assert!(keys.iter().any(|g| ["maj", "shift", "⇧"].iter().all(|n| g.as_array().unwrap().iter().any(|x| x == n))), "{keys:?}");
        }
        // The images at their points: half their pixels.
        let html = std::fs::read_to_string(out.join("fr/modelling.html")).unwrap();
        assert!(html.contains(r#"shelf-01-cuboid-tool.png" width="198" height="74""#), "{html}");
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
