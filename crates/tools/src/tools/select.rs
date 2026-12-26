//! Select: click, Shift+click, double-click to enter a module or open a part
//! (docs/model/opening-a-part.md), a click off its grey box to leave it. In an open part showing its
//! machinings, clicks take its machinings' tools. Dragging draws a selection rectangle (SketchUp):
//! left to right it takes the entities it encloses entirely (window), right to left those it
//! touches (crossing); Shift toggles them instead of replacing the selection.

use glam::DVec2;
use skraft_i18n::t;
use skraft_model::{EntityPath, GuidePath, Id};

use super::kit::marquee::{marquee_guides, marquee_hits, marquee_parts, toggled, toggled_paths};
use super::{Command, Cx, Marquee, Modifiers, Preview, Tool, ToolInput, ToolKind};

/// A drag shorter than this (pixels, both ways) is a click.
const MIN_MARQUEE: f64 = 3.0;

#[derive(Default)]
pub struct SelectTool {
    hover: Option<Id>,
    marquee: Option<Marquee>,
    /// The part under the cursor, at any depth (« Parts »).
    hover_part: Option<EntityPath>,
    /// The guide near the cursor, at any depth (« Parts »).
    hover_guide: Option<GuidePath>,
}

impl SelectTool {
    fn click(&self, px: DVec2, mods: Modifiers, cx: &Cx<'_>) -> Vec<Command> {
        // « Parts » (docs/tools/selection.md): a guide near the cursor, else the part under it,
        // at any depth.
        if cx.parts {
            if let Some(g) = cx.guide_at(px) {
                return if mods.toggle {
                    vec![Command::SelectPaths(cx.deep.to_vec(), toggled_paths(cx.deep_guides, &[g]))]
                } else {
                    vec![Command::SelectPaths(Vec::new(), vec![g])]
                };
            }
            return match cx.part_at(px) {
                Some(p) if mods.toggle => vec![Command::SelectPaths(toggled_paths(cx.deep, &[p]), cx.deep_guides.to_vec())],
                Some(p) => vec![Command::SelectPaths(vec![p], Vec::new())],
                None if mods.toggle => vec![],
                None => vec![Command::ClickOff(px)],
            };
        }
        let target = if let Some(g) = cx.pick_guide(px) {
            Some(Some(g))
        } else if cx.machinings_shown() {
            Some(cx.pick_body(px))
        } else {
            cx.pick(px).map(|h| cx.selectable(&h.path))
        };
        match target {
            Some(Some(id)) if mods.toggle => vec![Command::Select(toggled(cx.selection, &[id]))],
            Some(Some(id)) => vec![Command::Select(vec![id])],
            // Outside the context, or the void: off its box, it is left.
            _ if mods.toggle => vec![],
            _ => vec![Command::ClickOff(px)],
        }
    }
}

impl Tool for SelectTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Select
    }

    fn cursor(&self, cx: &Cx<'_>) -> Option<crate::tools::Cursor> {
        Some(if self.marquee.is_some() {
            crate::tools::Cursor::SelectRect
        } else if cx.shift_down {
            crate::tools::Cursor::SelectPlusMinus
        } else {
            crate::tools::Cursor::Select
        })
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        match input {
            ToolInput::Hover { px } => {
                let free = self.marquee.is_none();
                self.hover = if free && !cx.parts { cx.entity_at(*px) } else { None };
                self.hover_guide = if free && cx.parts { cx.guide_at(*px) } else { None };
                self.hover_part = if free && cx.parts && self.hover_guide.is_none() { cx.part_at(*px) } else { None };
                vec![]
            }
            ToolInput::Click { px, mods } => self.click(*px, *mods, cx),
            // Its first click has already left the context when off its box: a double-click
            // only enters (one level left per double-click, as per click).
            // On a body of the open part with a profile, while they show: its profile edited
            // (docs/model/bodies.md).
            ToolInput::DoubleClick { px, .. } => match cx.profiled_body_at(*px) {
                Some(body) => vec![Command::EditProfile(body)],
                // On a linked body: its source, where it is changed (docs/model/bodies.md#links).
                None if let Some(source) = cx.linked_source_at(*px) => vec![Command::SelectPath(source)],
                // On a composition: opened (docs/model/bodies.md#compositions).
                // On a node (a round, a chamfer, a taper): its menu, its tool or its children.
                None if let Some(group) = cx.composition_body_at(*px) => match cx.is_node(group) {
                    true => vec![Command::NodeMenu(group, *px)],
                    false => vec![Command::Enter(group)],
                },
                // On a generated body: its menu, its generator or its source (docs/decisions/0078).
                None if let Some(body) = cx.generated_body_at(*px) => vec![Command::NodeMenu(body, *px)],
                None => match cx.pick(*px).and_then(|h| cx.selectable(&h.path)) {
                    Some(id) => vec![Command::Enter(id)],
                    None => vec![],
                },
            },
            ToolInput::DragStart { px, .. } => {
                self.hover = None;
                self.hover_part = None;
                self.hover_guide = None;
                self.marquee = Some(Marquee::new(*px, *px));
                vec![]
            }
            ToolInput::Drag { px } => {
                if let Some(m) = &mut self.marquee {
                    *m = Marquee::new(m.from, *px);
                    if cx.parts {
                        m.paths = marquee_parts(cx, m.from, m.to, m.crossing);
                        m.guides = marquee_guides(cx, m.from, m.to, m.crossing);
                    } else {
                        m.hits = marquee_hits(cx, m.from, m.to, m.crossing);
                    }
                }
                vec![]
            }
            ToolInput::DragEnd { px, mods } => {
                // Esc during the drag dropped it.
                let Some(m) = self.marquee.take() else { return vec![] };
                if ((*px - m.from).abs()).max_element() < MIN_MARQUEE {
                    return self.click(*px, *mods, cx);
                }
                let m = Marquee::new(m.from, *px);
                if cx.parts {
                    let paths = marquee_parts(cx, m.from, m.to, m.crossing);
                    let guides = marquee_guides(cx, m.from, m.to, m.crossing);
                    if mods.toggle {
                        return vec![Command::SelectPaths(toggled_paths(cx.deep, &paths), toggled_paths(cx.deep_guides, &guides))];
                    }
                    return vec![Command::SelectPaths(paths, guides)];
                }
                let hits = marquee_hits(cx, m.from, m.to, m.crossing);
                if mods.toggle { vec![Command::Select(toggled(cx.selection, &hits))] } else { vec![Command::Select(hits)] }
            }
            ToolInput::Key { .. } | ToolInput::Vcb(_) | ToolInput::Value(_) => vec![],
        }
    }

    fn preview(&self, _: &Cx<'_>) -> Preview {
        Preview {
            hover: self.hover,
            hover_solid: self.hover_part.clone(),
            hover_guide: self.hover_guide.clone(),
            marquee: self.marquee.clone(),
            ..Default::default()
        }
    }

    fn status(&self, _: &Cx<'_>) -> String {
        match &self.marquee {
            Some(m) if m.crossing => t!("tool.select.hint.crossing"),
            Some(_) => t!("tool.select.hint.window"),
            None => t!("tool.select.hint.idle"),
        }
    }

    fn busy(&self) -> bool {
        self.marquee.is_some()
    }

    fn picks_parts(&self) -> bool {
        true
    }

    fn leave(&mut self) {
        self.hover = None;
        self.hover_part = None;
        self.hover_guide = None;
    }

    fn reset(&mut self) {
        self.hover = None;
        self.hover_part = None;
        self.hover_guide = None;
        self.marquee = None;
    }
}
