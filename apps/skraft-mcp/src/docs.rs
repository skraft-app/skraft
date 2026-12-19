//! The documents the server reads out to an agent, built into it (build.rs): the user guide's
//! pages — a tool's whole gesture, its keys and options — and the agent skills of `skills/`
//! — how to model through this server, and its traps (docs/control-protocol.md#agent-skills).
//! Tools of the MCP server only, not methods of the control protocol: they read no document.

use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

/// The language a page is read in when none is asked: the agent's, whatever the app's.
const LANGUAGE: &str = "en";

/// The server's own tools, as `tools/list` gives them.
pub fn tools() -> Vec<Value> {
    vec![
        json!({
            "name": "skill_read",
            "description": "Reads an agent skill built into this server: how to model in Skraft through these tools, the checks, the traps. Read `skraft-modeling` before the first change of a session. Without `skill`, lists the skills.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "skill": { "type": "string", "description": "The skill, such as skraft-modeling." },
                    "file": { "type": "string", "description": "One of its files (default SKILL.md)." },
                },
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": true },
        }),
        json!({
            "name": "guide_read",
            "description": "Reads a page of the Skraft user guide, as text: a tool's page tells its whole gesture, step by step, its keys, its options, what it refuses. `page`: a page's name or a tool's id (`tool_list` names each tool's page). Without `page`, lists the pages.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "page": { "type": "string", "description": "A page's name (cuboid, copy-line, parts) or a tool's id (copy_line)." },
                    "language": { "type": "string", "description": "The guide's language (default en; fr is the reference)." },
                },
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": true },
        }),
    ]
}

/// Answers the server's own tool `name`, if it is one: its text, or why it cannot.
pub fn call(name: &str, arguments: &Value) -> Option<Result<String, String>> {
    let arg = |key: &str| arguments.get(key).and_then(Value::as_str);
    let keys: &[&str] = match name {
        "skill_read" => &["skill", "file"],
        "guide_read" => &["page", "language"],
        _ => return None,
    };
    // Strict, as the methods are: an unknown argument refused, naming those it takes.
    if let Some(unknown) = arguments.as_object().and_then(|o| o.keys().find(|k| !keys.contains(&k.as_str()))) {
        return Some(Err(format!("{name} takes no argument {unknown:?} (its arguments: {keys:?})")));
    }
    Some(match name {
        "skill_read" => skill(arg("skill"), arg("file").unwrap_or("SKILL.md")),
        "guide_read" => page(arg("page"), arg("language").unwrap_or(LANGUAGE)),
        _ => return None,
    })
}

fn skill(skill: Option<&str>, file: &str) -> Result<String, String> {
    let Some(skill) = skill else {
        let list: Vec<String> =
            SKILLS.iter().filter(|s| s.1 == "SKILL.md").map(|(name, _, text)| format!("- {name}: {}", description(text))).collect();
        return Ok(format!("Skills (read one with `skill_read` and its `skill`):\n{}", list.join("\n")));
    };
    match SKILLS.iter().find(|s| s.0 == skill && s.1 == file) {
        Some((_, _, text)) => Ok((*text).to_owned()),
        None => {
            let skills: Vec<&str> = SKILLS.iter().filter(|s| s.1 == "SKILL.md").map(|s| s.0).collect();
            let files: Vec<&str> = SKILLS.iter().filter(|s| s.0 == skill).map(|s| s.1).collect();
            Err(format!("no file {file:?} in the skill {skill:?} (skills: {skills:?}; its files: {files:?})"))
        }
    }
}

/// A skill's `description:` (its front matter).
fn description(text: &str) -> &str {
    text.lines().find_map(|l| l.strip_prefix("description:")).map_or("", |d| d.trim().trim_matches('"'))
}

fn page(page: Option<&str>, language: &str) -> Result<String, String> {
    let languages: Vec<&str> = GUIDE.iter().fold(Vec::new(), |mut v, p| {
        if !v.contains(&p.0) {
            v.push(p.0);
        }
        v
    });
    if !languages.contains(&language) {
        return Err(format!("the guide has no language {language:?} (its languages: {languages:?})"));
    }
    let Some(asked) = page else {
        let list: Vec<String> =
            GUIDE.iter().filter(|p| p.0 == language).map(|(_, name, text)| format!("- {name}: {}", title(text))).collect();
        return Ok(format!("The guide's pages (read one with `guide_read` and its `page`):\n{}", list.join("\n")));
    };
    // A tool's id names its page (guide/tools.txt).
    let tools = skraft_guide_files::tool_pages();
    let name = tools.iter().find(|t| t.command == format!("tool.{asked}")).map_or(asked, |t| t.page.as_str());
    let found = |language: &str| GUIDE.iter().find(|p| p.0 == language && p.1 == name).map(|p| p.2);
    match (found(language), found("fr")) {
        (Some(text), _) => Ok(plain(text)),
        // Between two versions the translations may lag the French: said, then the French.
        (None, Some(text)) => Ok(format!("(No {language} page yet: the French reference.)\n\n{}", plain(text))),
        (None, None) => Err(format!("no page {asked:?} in the guide (`guide_read` without `page` lists them)")),
    }
}

/// A page's title, its first heading.
fn title(text: &str) -> &str {
    text.lines().find_map(|l| l.strip_prefix("# ")).unwrap_or("")
}

/// A page without its images, which an agent reading text cannot see, nor its translation
/// marks (`<!-- src: … -->`, docs/guide.md#translations).
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut blank = false;
    for line in text.lines() {
        if line.trim_start().starts_with("<!--") && line.trim_end().ends_with("-->") {
            continue;
        }
        let line = strip_images(line);
        let empty = line.trim().is_empty();
        if !(empty && blank) {
            out.push_str(&line);
            out.push('\n');
        }
        blank = empty;
    }
    out
}

/// `line` without its Markdown images (`![alt](path)`).
fn strip_images(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find("![") {
        let Some(end) = rest[start..].find("](").and_then(|m| rest[start + m..].find(')').map(|e| start + m + e + 1)) else { break };
        out.push_str(&rest[..start]);
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_s_page_is_read_by_its_id_without_its_images() {
        let text = page(Some("copy_line"), "fr").unwrap();
        assert!(text.starts_with("# "), "{text}");
        assert!(!text.contains("![") && !text.contains("<!--"), "images or marks left");
        assert!(!page(Some("cylinder"), "en").unwrap().contains("<!--"), "translation marks left");
        assert_eq!(page(Some("copy-line"), "fr").unwrap(), text);
        assert!(page(Some("hammer"), "fr").unwrap_err().contains("no page"));
        assert!(page(None, "fr").unwrap().contains("- cuboid: "));
        assert!(page(Some("cuboid"), "xx").unwrap_err().contains("no language"));
    }

    #[test]
    fn every_tool_has_its_page_built_in() {
        for tool in skraft_guide_files::tool_pages() {
            assert!(GUIDE.iter().any(|p| p.0 == "fr" && p.1 == tool.page), "{} has no page {}", tool.command, tool.page);
        }
    }

    #[test]
    fn the_skills_are_listed_and_read() {
        let list = skill(None, "SKILL.md").unwrap();
        assert!(list.contains("- skraft-modeling: "), "{list}");
        assert!(skill(Some("skraft-modeling"), "SKILL.md").unwrap().contains("name: skraft-modeling"));
        assert!(skill(Some("skraft-modeling"), "nope.md").unwrap_err().contains("its files"));
        let wrong = call("skill_read", &json!({ "name": "skraft-modeling" })).unwrap();
        assert!(wrong.unwrap_err().contains("its arguments"), "an unknown argument refused");
    }

    /// The tools and tool ids the skills name exist: a renamed one fails here, not in an
    /// agent's session.
    #[test]
    fn the_skills_name_only_real_tools() {
        let mut names: Vec<String> = skraft_control::methods().iter().map(|m| crate::mcp::tool_name(m.name)).collect();
        names.extend(tools().iter().map(|t| t["name"].as_str().unwrap().to_owned()));
        for (skill, file, text) in SKILLS {
            for word in text.split('`').skip(1).step_by(2) {
                let snake = word.contains('_') && word.chars().all(|c| c.is_ascii_lowercase() || c == '_');
                if snake && !word.starts_with('_') {
                    assert!(names.iter().any(|n| n == word), "{skill}/{file}: no tool `{word}`");
                }
            }
            for id in text.split("\"tool\": \"").skip(1).filter_map(|r| r.split('"').next()) {
                assert!(skraft_tools::ToolKind::from_id(id).is_some(), "{skill}/{file}: no tool id {id:?}");
            }
        }
    }

    #[test]
    fn images_go_and_text_stays() {
        assert_eq!(strip_images("a ![x](i.png) b ![y](j.png)"), "a  b ");
        assert_eq!(strip_images("[link](p.md)"), "[link](p.md)");
    }
}
