//! The round base: what Cylinder and Regular prism share (docs/tools/regular-prism.md), after
//! OpenCutList's `SmartDrawCircleActionHandler` — the centre, a point on the rim, then the
//! height; the rim snapped to the axes through the centre, its length measured as the shape says
//! (« Mesure », Tab), a value typed after the shape made taken by it. Each shape ([`Round`])
//! keeps its outline, its options, its texts and what it makes, with no test of a mode.

use super::*;

/// A shape drawn from its centre and a point on its rim: its outline and what it makes.
pub trait Round: Default {
    fn kind(&self) -> ToolKind;
    /// The pencil drawing the base, with the tool's icon (docs/ui/cursors.md).
    fn pencil(&self) -> crate::tools::Cursor;
    /// Its options past the measure read again from the editor's (each input).
    fn read(&mut self, _cx: &Cx<'_>) {}
    /// What the base's length measures ([`MEASURE`], read by the round base).
    fn measure(&self) -> Measure;
    fn set_measure(&mut self, m: Measure);
    /// The base's length shown and typed for a rim at `r` from the centre.
    fn across(&self, r: f64) -> f64 {
        match self.measure() {
            Measure::Radius => r,
            Measure::Diameter => 2.0 * r,
            Measure::Side => self.side(DVec2::X * r).map_or(r, |(a, b)| a.distance(b)),
        }
    }
    /// The segment the base's length is measured along, the rim at `rim` (local): from the
    /// centre, through it, or a side.
    fn measured(&self, rim: DVec2) -> (DVec2, DVec2) {
        match self.measure() {
            Measure::Diameter => (-rim, rim),
            Measure::Side => self.side(rim).unwrap_or((DVec2::ZERO, rim)),
            Measure::Radius => (DVec2::ZERO, rim),
        }
    }
    /// The side [`Measure::Side`] measures, the rim at `rim` (local); none for a shape without
    /// sides (its radius measured instead).
    fn side(&self, _rim: DVec2) -> Option<(DVec2, DVec2)> {
        None
    }
    /// Is it drawn from one of its sides, the first click the side's first end ([`BASE`])?
    fn by_side(&self) -> bool {
        false
    }
    /// Its centre and rim (local) drawn from the side running from the origin to `b`, on its
    /// left about the normal when `left`; none for a shape without sides.
    fn on_side(&self, _b: DVec2, _left: bool) -> Option<(DVec2, DVec2)> {
        None
    }
    /// Does its option `key` apply now (greyed otherwise, [`Tool::option_enabled`])?
    fn option_enabled(&self, _key: &str) -> bool {
        true
    }
    /// The hints of the steps from a side: its second end, the side of it the shape lies on.
    fn hint_side_end(&self) -> String {
        String::new()
    }
    fn hint_side_which(&self) -> String {
        String::new()
    }
    /// The outline drawn (`made` false: the rim's, as clicked) or made (`made`: moved by the
    /// offset `off`, rounded), about the centre, the rim at `rim` (local): `None` when nothing is
    /// left of it.
    fn outline(&self, rim: DVec2, off: f64, made: bool) -> Option<Vec<Corner>>;
    /// Where the height step draws the sides along the height, on the outline made `p`.
    fn verticals(&self, p: &[Corner]) -> Vec<DVec2>;
    /// The gauge at the cursor before the first click, `w` across: the outline drawn and the
    /// one made (the offset `off` and a fillet shown by their signs, not their sizes).
    fn gauge(&self, w: f64, off: f64) -> (Vec<Corner>, Vec<Corner>);
    /// What it makes, its centre at `origin`, the rim at `rim` (local), the offset `off`, its
    /// `height`; else why not (the step stays).
    fn primitive(&self, origin: DVec3, rim: DVec2, off: f64, height: f64) -> Result<Primitive, String>;
    /// Its options before the shared ones, the offset among them where it reads best.
    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption>;
    /// One of its options past the measure set.
    fn set_option(&mut self, _key: &str, _value: &OptionValue) {}
    fn length_suffix(&self, suffix: char) -> Option<&'static str>;
    /// The default of one of its options, when not 0 (a field lit off it).
    fn option_default(&self, _key: &str) -> Option<f64> {
        None
    }
    /// Its texts: the first step's hint, the rim step's, after the shape made, the rim's box,
    /// the height's box, nothing made, no rim.
    fn hint_center(&self) -> String;
    fn hint_rim(&self) -> String;
    fn hint_again(&self) -> String;
    fn vcb_rim(&self) -> String;
    fn vcb_height(&self) -> String;
    fn say_empty(&self) -> String;
    fn say_zero(&self) -> String;
}

/// A tool drawing a [`Round`] shape.
#[derive(Default)]
pub struct RoundTool<S: Round> {
    state: RoundState,
    first: First,
    snap: Option<Inference>,
    /// The height is centred ([`PULL_CENTERED`], as the editor last gave it).
    pull_centered: bool,
    shape: S,
    /// The shape made: this tool is then the previous one, taking the values typed after it.
    made: Option<Made<RoundState>>,
    /// The side the last shape was drawn from (its plane and first end, its second end, its
    /// side): a base typed after it keeps the first end and the direction.
    side: Option<(Frame, DVec3, bool)>,
}

/// How the base is drawn (saved): from its centre, or from one of its sides (the regular
/// prism's).
const BASE: &str = "base";
const BASE_CENTRE: &str = "centre";
const BASE_SIDE: &str = "side";

/// The measure option: what the base's length is (saved for each tool).
const MEASURE: &str = "measure";
const RADIUS: &str = "radius";
const DIAMETER: &str = "diameter";
/// A side's length (the regular prism's).
const SIDE_LENGTH: &str = "side_length";

/// What a round base's length measures ([`MEASURE`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Measure {
    /// From the centre to the rim.
    #[default]
    Radius,
    /// Through the centre, rim to rim.
    Diameter,
    /// A side of a regular polygon.
    Side,
}

impl Measure {
    /// The measure a choice of [`MEASURE`] names (the radius when none).
    fn of(choice: Option<&str>) -> Measure {
        match choice {
            Some(DIAMETER) => Measure::Diameter,
            Some(SIDE_LENGTH) => Measure::Side,
            _ => Measure::Radius,
        }
    }
}

#[derive(Default, Clone, Copy)]
pub(in crate::tools) enum RoundState {
    #[default]
    Center,
    /// The centre (`f.o`) is set; the rim follows the cursor, at `rim` (local, in the plane).
    Rim {
        f: Frame,
        rim: DVec3,
    },
    Height {
        f: Frame,
        rim: DVec3,
        h: f64,
    },
    /// From a side: its first end (`f.o`) is set; its second end follows the cursor, at `b`
    /// (the axes), as the prism's first side: `dir` the direction the first click gave,
    /// `locked` the plane it locked.
    SideEnd {
        f: Frame,
        dir: Option<DVec3>,
        locked: Option<DVec3>,
        b: DVec3,
    },
    /// The side is set, from `f.o` to `b`; the shape lies on its left (about the normal) when
    /// `left`, the side the cursor is on.
    SideWhich {
        f: Frame,
        b: DVec3,
        left: bool,
    },
}

/// A side measured, drawn bold over the outline (a dashed line there unseen), it and its length
/// in the plane's colour `color`, as the prism's sides.
fn side_line(d: &mut Drawer<'_>, o: DVec3, p: DVec3, color: [f32; 4]) {
    d.pen(Pen::new(color).bold().x_ray()).line(o, p).length(o, p, color, Some(0));
}

/// Is `p` on the left of the side from `f.o` to `b`, about the normal?
fn on_left(f: &Frame, b: DVec3, p: DVec3) -> bool {
    f.n.cross(b - f.o).dot(p - f.o) >= 0.0
}

/// The frame of a round base's centre: the plane the first step gives, its sides the usual ones
/// (the rim's direction is the cursor's).
fn center_frame(f: Frame) -> Frame {
    Frame::new(f.o, f.n, None)
}

/// The cursor's rim point `p` snapped onto the red, green or blue axis through the centre
/// (those lying in the plane) when it is drawn near it on screen; not on a plane seen nearly
/// edge on, where every point of it is near the cursor, nor for a point a pilot means exactly.
fn on_axis(cx: &Cx<'_>, px: DVec2, f: &Frame, p: DVec3) -> Option<DVec3> {
    if cx.exact_at(px).is_some() || cx.axes_ray(px).dir.dot(f.n).abs() < EDGE_ON {
        return None;
    }
    [DVec3::X, DVec3::Y, DVec3::Z]
        .into_iter()
        .filter(|a| a.dot(f.n).abs() < SQUARE)
        .map(|a| f.o + a * (p - f.o).dot(a))
        .filter(|q| (*q - f.o).length() >= MIN)
        .filter_map(|q| Some((q, cx.within(px, q, SQUARE_PX)?)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(q, _)| q)
}

/// The measure option of a round shape: its choices (`choices`: value, label, tip, icon), the
/// one saved (else the first).
fn measure_option(cx: &Cx<'_>, choices: Vec<OptionChoice>) -> ToolOption {
    let value = cx.choice(MEASURE).filter(|v| choices.iter().any(|c| c.value == *v)).unwrap_or(choices[0].value);
    ToolOption {
        key: MEASURE,
        label: t!("tool.cylinder.option.measure"),
        tip: t!("tool.cylinder.option.measure_tip"),
        value: OptionValue::Choice(value.into()),
        choices,
        saved: true,
        icon: None,
        swatch: None,
    }
}

/// The radius and diameter choices, their tips given.
fn radius_diameter(radius_tip: String, diameter_tip: String) -> [OptionChoice; 2] {
    [
        OptionChoice { value: RADIUS, label: t!("tool.cylinder.option.radius"), tip: radius_tip, icon: Some("measure_radius") },
        OptionChoice { value: DIAMETER, label: t!("tool.cylinder.option.diameter"), tip: diameter_tip, icon: Some("measure_diameter") },
    ]
}

impl<S: Round> RoundTool<S> {
    /// The shape drawn from the side `f.o`–`b`, `left` of it: its centre's frame and its rim.
    fn based(&self, f: &Frame, b: DVec3, left: bool) -> Option<(Frame, DVec3)> {
        let (c, rim) = self.shape.on_side(f.local(b).truncate(), left)?;
        Some((Frame { o: f.at(c.extend(0.0)), ..*f }, rim.extend(0.0)))
    }

    /// The height step of the shape drawn from the side `f.o`–`b`, `left` of it (kept for a
    /// base typed after it).
    fn side_height(&mut self, f: Frame, b: DVec3, left: bool) {
        if let Some((g, rim)) = self.based(&f, b, left) {
            self.state = RoundState::Height { f: g, rim, h: 0.0 };
            self.side = Some((f, b, left));
        }
    }

    /// The side of `f.o`–`b` a shape typed at once lies on: the one where it is over the face the
    /// side is on (a part's top: inside it), else its left.
    fn first_side(&self, cx: &Cx<'_>, f: &Frame, b: DVec3) -> bool {
        let over_face = |left: bool| {
            let Some((g, _)) = self.based(f, b, left) else { return false };
            let Some(px) = cx.camera.project(cx.to_world(g.o), cx.size) else { return false };
            cx.infer(px, |_| true, None)
                .and_then(|i| hit_face(cx, &i))
                .is_some_and(|(n, q)| n.cross(f.n).length() < SQUARE.sqrt() && (f.o - q).dot(n).abs() < ON)
        };
        over_face(true) || !over_face(false)
    }

    /// [`Tool::input`] at the steps from a side: its second end, the side of it the shape lies
    /// on ([`RoundState::SideEnd`], [`RoundState::SideWhich`]).
    fn input_side(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        match (input, self.state) {
            (ToolInput::Hover { px }, RoundState::SideEnd { f, dir, locked, .. }) => {
                // As the prism's first side ([`segment_end`]), its plane the one it sets.
                if let Some((p, n, snap)) = segment_end(cx, *px, f.o, f.n, dir, locked, cx.lock()) {
                    let f = if n == f.n { f } else { Frame::new(f.o, n, dir) };
                    self.state = RoundState::SideEnd { f, dir, locked, b: p };
                    self.snap = snap.filter(|i| i.kind != InferKind::OnPlane);
                }
            }
            (ToolInput::Click { .. }, RoundState::SideEnd { f, b, .. }) if b.distance(f.o) >= MIN => {
                self.state = RoundState::SideWhich { f, b, left: self.first_side(cx, &f, b) };
            }
            (ToolInput::Hover { px }, RoundState::SideWhich { f, b, left }) => {
                if let Some((p, _)) = on_plane(cx, *px, &f) {
                    // On the side's line: the side it was on.
                    let across = f.n.cross((b - f.o).normalize_or_zero()).dot(p - f.o);
                    let left = if across.abs() < ON { left } else { on_left(&f, b, p) };
                    self.state = RoundState::SideWhich { f, b, left };
                }
                self.snap = None;
            }
            (ToolInput::Click { .. }, RoundState::SideWhich { f, b, left }) => self.side_height(f, b, left),
            (ToolInput::Value(VcbValue::Lengths(v)), RoundState::SideEnd { f, b, .. }) => {
                if v[0] < MIN {
                    return vec![super::super::refuse(self.shape.say_zero())];
                }
                // The length typed, the way the cursor gave.
                let b = f.o + (b - f.o).try_normalize().unwrap_or(f.u) * v[0];
                let left = self.first_side(cx, &f, b);
                self.state = RoundState::SideWhich { f, b, left };
                if let Some(&h) = v.get(1) {
                    self.side_height(f, b, left);
                    return self.pulled(cx, pull_of(h, self.pull_centered));
                }
            }
            (ToolInput::Value(VcbValue::Lengths(v)), RoundState::SideWhich { f, b, left }) => {
                self.side_height(f, b, left);
                return self.pulled(cx, pull_of(v[0], self.pull_centered));
            }
            _ => {}
        }
        vec![]
    }

    fn finish(&mut self, cx: &Cx<'_>, f: Frame, rim: DVec3, h: f64) -> Vec<Command> {
        // The step it is made from, kept for a value typed after it.
        let step = match self.state {
            RoundState::Height { f, rim, .. } => Some(RoundState::Height { f, rim, h }),
            _ => None,
        };
        let (z0, z1) = span(h, self.pull_centered);
        if rim.length() < MIN || z1 - z0 < MIN {
            self.state = RoundState::Center;
            return vec![super::super::refuse(self.shape.say_empty())];
        }
        let (origin, placement) = f.origin(f.o.truncate(), DVec2::ZERO, z0);
        // The outline moved by the offset (measured as the diameter too: the outline moves).
        let primitive = match self.shape.primitive(origin, rim.truncate(), cx.length(OFFSET), z1 - z0) {
            Ok(p) => p,
            // Refused for its outline (a fillet too big): the step stays, to change it.
            Err(why) => return vec![super::super::refuse(why)],
        };
        self.state = RoundState::Center;
        self.first.made(cx, primitive, placement, z1 - z0, step, &mut self.made)
    }

    /// The height step ends at `h`: the shape, or, without a height, a word and the step stays.
    fn pulled(&mut self, cx: &Cx<'_>, h: f64) -> Vec<Command> {
        let RoundState::Height { f, rim, .. } = self.state else { return vec![] };
        if h.abs() < MIN {
            self.state = RoundState::Height { f, rim, h };
            return vec![super::super::refuse(self.shape.say_empty())];
        }
        self.finish(cx, f, rim, h)
    }
}

/// A value typed after the shape made (docs/tools/interaction.md#the-previous-tool): alone, its
/// height; two, its base's length and height. Made again in its place, the height unsigned,
/// going the way it was drawn.
impl<S: Round> Replays for RoundTool<S> {
    type Step = RoundState;
    fn made(&mut self) -> &mut Option<Made<RoundState>> {
        &mut self.made
    }
    fn resume(&mut self, step: &RoundState) {
        self.state = *step;
    }
    fn settle(&mut self) {
        self.state = RoundState::Center;
    }
    /// The height step put back, or the rim's for a base typed: the height signed the way it
    /// was drawn, played through `input`.
    fn play(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        let (ToolInput::Value(VcbValue::Lengths(v)), RoundState::Height { f, rim, h }) = (input, self.state) else {
            return Vec::new();
        };
        let whole_h = whole(h, self.pull_centered);
        let value = match v.as_slice() {
            [t] => vec![sign(whole_h) * t],
            // From a side: its first end and direction kept, its length typed.
            [r, t, ..] if self.shape.by_side() && self.side.is_some() => {
                let (g, b, left) = self.side.unwrap_or((f, f.o, true));
                let u = (b - g.o).try_normalize().unwrap_or(g.u);
                self.state = RoundState::SideWhich { f: g, b: g.o + u * r.abs(), left };
                vec![sign(whole_h) * t]
            }
            [r, t, ..] => {
                self.state = RoundState::Rim { f, rim };
                vec![r.abs(), sign(whole_h) * t]
            }
            [] => return Vec::new(),
        };
        self.input(&ToolInput::Value(VcbValue::Lengths(value)), cx)
    }
}

impl<S: Round> Tool for RoundTool<S> {
    fn kind(&self) -> ToolKind {
        self.shape.kind()
    }

    /// OCL's pencil, then its `STATE_PULL`.
    fn cursor(&self, _cx: &Cx<'_>) -> Option<crate::tools::Cursor> {
        Some(if matches!(self.state, RoundState::Height { .. }) { crate::tools::Cursor::Pull } else { self.shape.pencil() })
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.pull_centered = cx.toggle(PULL_CENTERED);
        self.shape.set_measure(Measure::of(cx.choice(MEASURE)));
        self.shape.read(cx);
        if let Some(out) = typed_again(self, input, cx) {
            return out;
        }
        if matches!(self.state, RoundState::SideEnd { .. } | RoundState::SideWhich { .. }) {
            return self.input_side(input, cx);
        }
        match (input, self.state) {
            (ToolInput::Key { key: Key::Copy, .. }, RoundState::Height { .. }) => {
                return vec![Command::SetOption { key: PULL_CENTERED, value: OptionValue::Toggle(!self.pull_centered) }];
            }
            // Shift tapped with the copy modifier held over a disc: that circle as the base.
            (ToolInput::Key { key: Key::Shift, .. }, RoundState::Center) if cx.copy_down => {
                if let Some((c, r, n)) =
                    self.first.at.as_ref().and_then(|s| s.face.as_ref()).and_then(|face| face.disc.map(|(c, r)| (c, r, face.normal)))
                {
                    let f = Frame::new(cx.to_axes(c), dir_to_axes(cx, n), None);
                    self.state = RoundState::Height { f, rim: DVec3::X * r, h: 0.0 };
                    self.first.from_corner = false;
                }
            }
            (ToolInput::Key { key, .. }, RoundState::Center) => return first_key(*key, &self.first).into_iter().collect(),
            (ToolInput::Hover { px }, RoundState::Center) => self.first.hover(cx, *px),
            (ToolInput::Hover { px }, RoundState::Rim { f, .. }) => {
                if let Some((p, snap)) = on_plane(cx, *px, &f) {
                    // Not taken from a feature: drawn near an axis through the centre, along it.
                    let p = if snapped(&snap) { p } else { on_axis(cx, *px, &f, p).unwrap_or(p) };
                    self.state = RoundState::Rim { f, rim: f.local(p) };
                    self.snap = snap;
                }
            }
            (ToolInput::Hover { px }, RoundState::Height { f, rim, .. }) => {
                let (h, snap) = pull_at(cx, *px, &f, f.at(rim), f.o, self.pull_centered);
                self.state = RoundState::Height { f, rim, h };
                self.snap = snap;
            }
            (ToolInput::Click { px, .. }, RoundState::Center) => {
                if let Some(s) = start_at(cx, *px) {
                    self.first.from_corner = false;
                    self.side = None;
                    if self.shape.by_side() {
                        // As the prism's first corner: the plane an arrow locked kept, the arrows
                        // then free for the side's direction.
                        self.state = RoundState::SideEnd { f: s.f, dir: s.dir, locked: locked_normal(cx), b: s.f.o };
                        return vec![Command::ClearLocks];
                    }
                    self.state = RoundState::Rim { f: center_frame(s.f), rim: DVec3::ZERO };
                }
            }
            (ToolInput::Click { .. }, RoundState::Rim { f, rim }) if rim.length() >= MIN => {
                self.state = RoundState::Height { f, rim, h: 0.0 };
            }
            (ToolInput::Click { .. }, RoundState::Height { h, .. }) => return self.pulled(cx, h),
            (ToolInput::DoubleClick { .. }, RoundState::Height { .. }) => {
                if let Some(last) = cx.last_height {
                    return self.pulled(cx, pull_of(last, self.pull_centered));
                }
            }
            (ToolInput::Value(VcbValue::Lengths(v)), RoundState::Center) => {
                if let Some((f, dir)) = self.first.typed(v) {
                    self.first.from_corner = false;
                    self.side = None;
                    if self.shape.by_side() {
                        self.state = RoundState::SideEnd { f, dir, locked: locked_normal(cx), b: f.o };
                        return vec![Command::ClearLocks];
                    }
                    self.state = RoundState::Rim { f: center_frame(f), rim: DVec3::ZERO };
                }
            }
            (ToolInput::Value(VcbValue::Lengths(v)), RoundState::Rim { f, rim }) => {
                // The length typed, as measured, back to the rim's distance.
                let r = v[0] * 1.0 / self.shape.across(1.0);
                if r < MIN {
                    return vec![super::super::refuse(self.shape.say_zero())];
                }
                // The typed rim, the way the cursor gave.
                self.state = RoundState::Height { f, rim: rim.try_normalize().unwrap_or(DVec3::X) * r, h: 0.0 };
                if let Some(&h) = v.get(1) {
                    return self.pulled(cx, pull_of(h, self.pull_centered));
                }
            }
            (ToolInput::Value(VcbValue::Lengths(v)), RoundState::Height { .. }) => {
                return self.pulled(cx, pull_of(v[0], self.pull_centered));
            }
            _ => {}
        }
        vec![]
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let off = cx.length(OFFSET);
        let mut drawing = Drawing::default();
        let d = &mut cx.axes_drawer(&mut drawing);
        // The module « Dessiner dans » draws in, at every step (docs/tools/draw-options.md).
        self.first.container_preview(cx, d);
        let mut inference = self.snap.clone();
        // The outline drawn and the one made, at the heights `zs`.
        let rims = |d: &mut Drawer<'_>, f: &Frame, rim: DVec3, zs: &[f64]| {
            let drawn = self.shape.outline(rim.truncate(), 0.0, false);
            let made = self.shape.outline(rim.truncate(), off, true);
            for &z in zs {
                outlines(d, f, drawn.as_deref(), made.as_deref(), z, plane_color(cx, f));
            }
            made
        };
        let mut body = None;
        match self.state {
            RoundState::Center => {
                inference = self.first.inference();
                if let Some(s) = &self.first.at {
                    // With an offset or a fillet, the one drawn dashed and the one made solid,
                    // their signs, not their sizes (OCL's `_preview_shape_start`).
                    let f = s.f;
                    let w = d.px(f.o, GAUGE_PX);
                    let (drawn, made) = self.shape.gauge(w, gauge_offset(cx, w));
                    body = gauge(cx, d, &f, &drawn, &made, plane_color(cx, &f));
                }
                self.first.preview(d);
            }
            RoundState::Rim { f, rim } => {
                let made = rims(d, &f, rim, &[0.0]);
                body = made.and_then(|p| body_ghost(cx, &f, &p, None));
                d.mark(f.o);
                // Along what is measured: from the centre, through it, or along a side.
                let (a, b) = self.shape.measured(rim.truncate());
                let (o, p) = (f.at(a.extend(0.0)), f.at(b.extend(0.0)));
                if self.shape.measure() == Measure::Side {
                    side_line(d, o, p, plane_color(cx, &f));
                } else {
                    let color = axis_color(p - o).unwrap_or(INK);
                    d.pen(Pen::dimension(color)).line(o, p).length(o, p, color, Some(0));
                }
            }
            RoundState::SideEnd { f, b, .. } => {
                d.mark(f.o);
                segment_preview(cx, d, f.o, b, plane_color(cx, &f), false, cx.lock());
            }
            RoundState::SideWhich { f, b, left } => {
                if let Some((g, rim)) = self.based(&f, b, left) {
                    let made = rims(d, &g, rim, &[0.0]);
                    body = made.and_then(|p| body_ghost(cx, &g, &p, None));
                }
                side_line(d, f.o, b, plane_color(cx, &f));
            }
            RoundState::Height { f, rim, h } => {
                let (z0, z1) = span(h, self.pull_centered);
                let made = rims(d, &f, rim, &[z0, z1]);
                if let Some(p) = &made {
                    let sides = self.shape.verticals(p).into_iter().map(|q| f.at(q.extend(z0)));
                    d.pen(pen(plane_color(cx, &f), false)).segments(sides.map(|a| (a, a + f.n * (z1 - z0))));
                    body = body_ghost(cx, &f, p, (h.abs() >= MIN).then_some((z0, z1)));
                }
                d.length(f.at(rim + DVec3::Z * z0), f.at(rim + DVec3::Z * z1), BLUE, Some(0));
            }
        }
        Preview { drawing, inference, body, ..Default::default() }
    }

    fn status(&self, _: &Cx<'_>) -> String {
        if self.made.is_some() {
            return self.shape.hint_again();
        }
        match self.state {
            RoundState::Center => self.shape.hint_center(),
            RoundState::Rim { .. } => self.shape.hint_rim(),
            RoundState::Height { .. } => t!("tool.shape.hint.height", copy_key = copy_key()),
            RoundState::SideEnd { .. } => self.shape.hint_side_end(),
            RoundState::SideWhich { .. } => self.shape.hint_side_which(),
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        // Made: its height, then its base's length, unsigned (`again`).
        if let Some(Made { step: RoundState::Height { rim, h, .. }, .. }) = &self.made {
            let lengths = vec![whole(*h, self.pull_centered).abs(), self.shape.across(rim.length())];
            return Some(Vcb::new(self.shape.vcb_height(), VcbKind::Lengths(lengths)).optional(1));
        }
        match self.state {
            RoundState::Center => self.first.vcb(),
            RoundState::Rim { rim, .. } => {
                Some(Vcb::new(self.shape.vcb_rim(), VcbKind::Lengths(vec![self.shape.across(rim.length()), 0.0])).optional(1))
            }
            RoundState::Height { h, .. } => Some(Vcb::new(self.shape.vcb_height(), VcbKind::Lengths(vec![whole(h, self.pull_centered)]))),
            RoundState::SideEnd { f, b, .. } => {
                Some(Vcb::new(self.shape.vcb_rim(), VcbKind::Lengths(vec![b.distance(f.o), 0.0])).optional(1))
            }
            RoundState::SideWhich { .. } => Some(Vcb::new(self.shape.vcb_height(), VcbKind::Lengths(vec![0.0]))),
        }
    }

    fn busy(&self) -> bool {
        !matches!(self.state, RoundState::Center)
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        drawing_options(cx, &self.first, self.shape.options(cx).into_iter().chain(shared_options(cx, &self.first)))
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (PULL_CENTERED, OptionValue::Toggle(on)) => self.pull_centered = *on,
            (FROM_CORNER, OptionValue::Toggle(on)) => self.first.from_corner = *on,
            (MEASURE, OptionValue::Choice(v)) => self.shape.set_measure(Measure::of(Some(v))),
            _ => self.shape.set_option(key, value),
        }
    }

    fn length_suffix(&self, suffix: char) -> Option<&'static str> {
        self.shape.length_suffix(suffix)
    }

    fn option_default(&self, key: &str) -> Option<f64> {
        self.shape.option_default(key)
    }

    fn option_enabled(&self, key: &str) -> bool {
        self.shape.option_enabled(key)
    }

    fn down_locks_face(&self) -> bool {
        matches!(self.state, RoundState::Center)
    }

    fn drag_clicks(&self) -> DragClicks {
        if matches!(self.state, RoundState::Center) { DragClicks::PressAndRelease } else { DragClicks::Release }
    }

    fn leave(&mut self) {
        self.first.leave();
        self.snap = None;
    }

    fn back(&mut self) {
        self.state = match self.state {
            // Drawn from a side: back to the side's step.
            RoundState::Height { .. } if self.shape.by_side() && self.side.is_some() => {
                self.side.map_or(RoundState::Center, |(f, b, left)| RoundState::SideWhich { f, b, left })
            }
            RoundState::Height { f, rim, .. } => RoundState::Rim { f, rim },
            RoundState::SideWhich { f, b, .. } => RoundState::SideEnd { f, dir: None, locked: None, b },
            _ => RoundState::Center,
        };
        self.snap = None;
    }

    fn reset(&mut self) {
        self.state = RoundState::Center;
        self.snap = None;
    }
}

// ---- Cylinder ----------------------------------------------------------------------------------

/// The cylinder: a disc, measured by its radius or its diameter.
#[derive(Default)]
pub struct Circle {
    /// Its radius or its diameter ([`MEASURE`], as the round base last read it).
    measure: Measure,
}

pub type CylinderTool = RoundTool<Circle>;

/// The disc of radius `r` about the origin: two half circles (as `BodyProfile::of` reads a
/// cylinder's).
fn disc(r: f64) -> Vec<Corner> {
    vec![Corner::arc(DVec2::X * r, 1.0), Corner::arc(-DVec2::X * r, 1.0)]
}

impl Round for Circle {
    fn kind(&self) -> ToolKind {
        ToolKind::Cylinder
    }

    fn pencil(&self) -> crate::tools::Cursor {
        crate::tools::Cursor::PencilCylinder
    }

    fn measure(&self) -> Measure {
        self.measure
    }

    /// A side, which a circle has none of, is its radius.
    fn set_measure(&mut self, m: Measure) {
        self.measure = if m == Measure::Side { Measure::Radius } else { m };
    }

    fn outline(&self, rim: DVec2, off: f64, made: bool) -> Option<Vec<Corner>> {
        let r = rim.length() + if made { off } else { 0.0 };
        (r >= MIN).then(|| disc(r))
    }

    /// The four sides along the frame's axes (a circle has none of its own).
    fn verticals(&self, p: &[Corner]) -> Vec<DVec2> {
        let r = p.first().map_or(0.0, |c| c.p.length());
        [DVec2::X, DVec2::Y, -DVec2::X, -DVec2::Y].map(|a| a * r).to_vec()
    }

    fn gauge(&self, w: f64, off: f64) -> (Vec<Corner>, Vec<Corner>) {
        (disc(w / 2.0), disc(w / 2.0 + off))
    }

    fn primitive(&self, origin: DVec3, rim: DVec2, off: f64, height: f64) -> Result<Primitive, String> {
        let radius = rim.length() + off;
        if radius < MIN {
            return Err(t!("tool.shape.say.offset_empty"));
        }
        Ok(Primitive::Cylinder { origin, radius, height })
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let choices = radius_diameter(t!("tool.cylinder.option.radius_tip"), t!("tool.cylinder.option.diameter_tip"));
        vec![offset_option(cx), measure_option(cx, choices.into())]
    }

    fn length_suffix(&self, _suffix: char) -> Option<&'static str> {
        None
    }

    fn hint_center(&self) -> String {
        t!("tool.cylinder.hint.center", copy_key = copy_key(), alt_key = alt_key())
    }

    fn hint_rim(&self) -> String {
        let list = super::super::list_separator();
        if self.measure == Measure::Diameter {
            t!("tool.cylinder.hint.diameter", list = list)
        } else {
            t!("tool.cylinder.hint.radius", list = list)
        }
    }

    fn hint_again(&self) -> String {
        let list = super::super::list_separator();
        if self.measure == Measure::Diameter {
            t!("tool.cylinder.hint.again_diameter", list = list)
        } else {
            t!("tool.cylinder.hint.again", list = list)
        }
    }

    fn vcb_rim(&self) -> String {
        if self.measure == Measure::Diameter { t!("tool.cylinder.vcb.diameter") } else { t!("tool.cylinder.vcb.radius") }
    }

    fn vcb_height(&self) -> String {
        t!("tool.cylinder.vcb.height")
    }

    fn say_empty(&self) -> String {
        t!("tool.cylinder.say.empty")
    }

    fn say_zero(&self) -> String {
        t!("tool.cylinder.say.zero_radius")
    }
}

// ---- Regular prism -----------------------------------------------------------------------------

/// The regular prism's sides (saved; typed `6s`, as OCL's segments), within OCL's bounds.
const SIDES: &str = "sides";
const DEFAULT_SIDES: u32 = 6;
const MIN_SIDES: u32 = 3;
const MAX_SIDES: u32 = 999;

/// The sides `n` saved, within bounds (6 when none is).
fn sides_of(n: Option<u32>) -> u32 {
    n.unwrap_or(DEFAULT_SIDES).clamp(MIN_SIDES, MAX_SIDES)
}
/// Its rim point (saved): a corner, or the middle of a side — the radius then the centre's
/// distance to a side, the diameter the distance across flats.
const POINT: &str = "point";
const CORNER: &str = "corner";
const SIDE: &str = "side";

/// The regular prism: a regular polygon of [`SIDES`] sides, its rim point a corner or a side's
/// middle ([`POINT`]), measured from the centre or across ([`MEASURE`]); its corners rounded by
/// the fillet.
#[derive(Clone, Copy)]
pub struct Polygon {
    sides: u32,
    measure: Measure,
    /// Drawn from a side ([`BASE`]): its length the side's, a corner at each end.
    by_side: bool,
    /// The rim point is a side's middle, not a corner.
    side: bool,
    fillet: f64,
}

impl Default for Polygon {
    fn default() -> Self {
        Polygon { sides: DEFAULT_SIDES, measure: Measure::Radius, by_side: false, side: false, fillet: 0.0 }
    }
}

pub type RegularPrismTool = RoundTool<Polygon>;

impl Polygon {
    /// The half angle a side spans from the centre.
    fn half(&self) -> f64 {
        std::f64::consts::PI / self.sides as f64
    }

    /// The apothem (centre to a side's middle) of the polygon whose rim point is at `r`.
    fn apothem(&self, r: f64) -> f64 {
        if self.side { r } else { r * self.half().cos() }
    }

    /// Drawn from a side or not: from a side, what the box says is a side, its rim a corner.
    fn set_by_side(&mut self, on: bool) {
        self.by_side = on;
        if on {
            self.measure = Measure::Side;
            self.side = false;
        }
    }

    /// The radius (centre to a corner) of the polygon whose rim point is at `r`.
    fn corner_radius(&self, r: f64) -> f64 {
        if self.side { r / self.half().cos() } else { r }
    }

    /// The corners of the polygon of apothem `a`, the rim at `rim`'s angle (a corner there, or a
    /// side's middle), counter-clockwise. The first side is the one running nearest the frame's
    /// red side, else its green one: the part's red axis goes by the first of its longest edges
    /// (docs/model/data-model.md), all equal here, so its axes follow the drawing's, as a
    /// cylinder's do.
    fn corners(&self, rim: DVec2, a: f64) -> Vec<DVec2> {
        let start = rim.to_angle() + if self.side { self.half() } else { 0.0 };
        let r = a / self.half().cos();
        let mut p: Vec<DVec2> = (0..self.sides).map(|i| DVec2::from_angle(start + 2.0 * self.half() * i as f64) * r).collect();
        let along = |i: usize| {
            let d = (p[(i + 1) % p.len()] - p[i]).normalize_or_zero();
            d.x.abs().max(d.y.abs() - 1e-6)
        };
        let first = (0..p.len()).fold(0, |best, i| if along(i) > along(best) + 1e-9 { i } else { best });
        p.rotate_left(first);
        p
    }

    /// The polygon of apothem `a` ([`Polygon::corners`]), its corners rounded by the fillet when
    /// `rounded`.
    fn shape(&self, rim: DVec2, a: f64, rounded: bool) -> Vec<Corner> {
        let p = profile::polygon(&self.corners(rim, a));
        if rounded && self.fillet > 0.0 { profile::with_fillets(&p, self.fillet) } else { p }
    }

    /// What the length typed measures, as a box's label and as said in a hint.
    fn length_names(&self) -> (String, String) {
        match (self.measure, self.side) {
            (Measure::Side, _) => (t!("tool.regular_prism.vcb.side_length"), t!("tool.regular_prism.length.side_length")),
            (Measure::Radius, false) => (t!("tool.cylinder.vcb.radius"), t!("tool.regular_prism.length.radius")),
            (Measure::Diameter, false) => (t!("tool.cylinder.vcb.diameter"), t!("tool.regular_prism.length.diameter")),
            (Measure::Radius, true) => (t!("tool.regular_prism.vcb.to_flat"), t!("tool.regular_prism.length.to_flat")),
            (Measure::Diameter, true) => (t!("tool.regular_prism.vcb.across_flats"), t!("tool.regular_prism.length.across_flats")),
        }
    }
}

impl Round for Polygon {
    fn kind(&self) -> ToolKind {
        ToolKind::RegularPrism
    }

    fn pencil(&self) -> crate::tools::Cursor {
        crate::tools::Cursor::PencilRegularPrism
    }

    fn read(&mut self, cx: &Cx<'_>) {
        self.sides = sides_of(cx.count(SIDES));
        self.side = cx.choice(POINT) == Some(SIDE);
        self.fillet = cx.length(FILLET);
        self.set_by_side(cx.choice(BASE) == Some(BASE_SIDE));
    }

    fn by_side(&self) -> bool {
        self.by_side
    }

    /// The side's middle, its centre `R cos(π/n)` across it: the rim the corner at the origin.
    fn on_side(&self, b: DVec2, left: bool) -> Option<(DVec2, DVec2)> {
        let u = b.try_normalize()?;
        let across = if left { u.perp() } else { -u.perp() };
        let c = b / 2.0 + across * (b.length() / 2.0 / self.half().tan());
        Some((c, -c))
    }

    /// From a side, the length is the side's and its ends the corners: no measure nor point.
    fn option_enabled(&self, key: &str) -> bool {
        !(self.by_side && (key == MEASURE || key == POINT))
    }

    fn hint_side_end(&self) -> String {
        t!("tool.regular_prism.hint.side_end", list = super::super::list_separator())
    }

    fn hint_side_which(&self) -> String {
        t!("tool.regular_prism.hint.side_which")
    }

    fn measure(&self) -> Measure {
        self.measure
    }

    /// From a side, a side's length whatever « Mesure » says.
    fn set_measure(&mut self, m: Measure) {
        self.measure = if self.by_side { Measure::Side } else { m };
    }

    /// From the corner at the rim to the next one, or across the side whose middle the rim is:
    /// 2R sin(π/n) long.
    fn side(&self, rim: DVec2) -> Option<(DVec2, DVec2)> {
        let (r, at, h) = (self.corner_radius(rim.length()), rim.to_angle(), self.half());
        Some(if self.side {
            (DVec2::from_angle(at - h) * r, DVec2::from_angle(at + h) * r)
        } else {
            (rim, DVec2::from_angle(at + 2.0 * h) * r)
        })
    }

    fn outline(&self, rim: DVec2, off: f64, made: bool) -> Option<Vec<Corner>> {
        let a = self.apothem(rim.length()) + if made { off } else { 0.0 };
        if a < MIN {
            return None;
        }
        // A fillet too big draws sharp: the click is refused (`primitive`).
        Some(self.shape(rim, a, made && self.fillet < a))
    }

    /// Its corners, or both ends of each rounded one.
    fn verticals(&self, p: &[Corner]) -> Vec<DVec2> {
        profile::rounded(p).iter().map(|c| c.p).collect()
    }

    /// `w` across its corners; from a side, a corner on the cursor, its first side along the
    /// frame's first axis, the polygon on its left (as one drawn there).
    fn gauge(&self, w: f64, off: f64) -> (Vec<Corner>, Vec<Corner>) {
        let fillet = if self.fillet > 0.0 { GAUGE_FILLET * w } else { 0.0 };
        let corner = Polygon { side: false, ..*self };
        let r = w / 2.0;
        let (c, rim) = if self.by_side { self.on_side(DVec2::X * 2.0 * r * self.half().sin(), true) } else { None }
            .unwrap_or((DVec2::ZERO, DVec2::X * r));
        let corners: Vec<DVec2> = corner.corners(rim, r * self.half().cos()).into_iter().map(|p| p + c).collect();
        let drawn = profile::polygon(&corners);
        (drawn.clone(), gauge_made(drawn, off, fillet))
    }

    fn primitive(&self, origin: DVec3, rim: DVec2, off: f64, height: f64) -> Result<Primitive, String> {
        let a = self.apothem(rim.length()) + off;
        if a < MIN {
            return Err(t!("tool.shape.say.offset_empty"));
        }
        // A fillet as large as the apothem leaves no side: a circle, the cylinder's.
        if self.fillet >= a - MIN {
            return Err(t!("tool.regular_prism.say.fillet_too_big"));
        }
        Ok(Primitive::Prism { origin, profile: self.shape(rim, a, true), height })
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let sides = ToolOption {
            key: SIDES,
            label: t!("tool.regular_prism.option.sides"),
            tip: t!("tool.regular_prism.option.sides_tip"),
            value: OptionValue::Count(sides_of(cx.count(SIDES))),
            choices: Vec::new(),
            saved: true,
            icon: None,
            swatch: None,
        };
        let [radius, diameter] = radius_diameter(t!("tool.regular_prism.option.radius_tip"), t!("tool.regular_prism.option.diameter_tip"));
        let side = OptionChoice {
            value: SIDE_LENGTH,
            label: t!("tool.regular_prism.option.side_length"),
            tip: t!("tool.regular_prism.option.side_length_tip"),
            icon: Some("measure_side"),
        };
        let measure = [radius, diameter, side];
        let point = ToolOption {
            key: POINT,
            label: t!("tool.regular_prism.option.point"),
            tip: t!("tool.regular_prism.option.point_tip"),
            value: OptionValue::Choice(if cx.choice(POINT) == Some(SIDE) { SIDE } else { CORNER }.into()),
            choices: vec![
                OptionChoice {
                    value: CORNER,
                    label: t!("tool.regular_prism.option.corner"),
                    tip: t!("tool.regular_prism.option.corner_tip"),
                    icon: Some("point_corner"),
                },
                OptionChoice {
                    value: SIDE,
                    label: t!("tool.regular_prism.option.side"),
                    tip: t!("tool.regular_prism.option.side_tip"),
                    icon: Some("point_side"),
                },
            ],
            saved: true,
            icon: None,
            swatch: None,
        };
        // The shape first, then how the rim is read (docs/tools/regular-prism.md#options).
        let by_side = cx.choice(BASE) == Some(BASE_SIDE);
        let base = ToolOption {
            key: BASE,
            label: t!("tool.regular_prism.option.base"),
            tip: t!("tool.regular_prism.option.base_tip"),
            value: OptionValue::Choice(if by_side { BASE_SIDE } else { BASE_CENTRE }.into()),
            choices: vec![
                OptionChoice {
                    value: BASE_CENTRE,
                    label: t!("tool.regular_prism.option.base_centre"),
                    tip: t!("tool.regular_prism.option.base_centre_tip"),
                    icon: Some("base_centre"),
                },
                OptionChoice {
                    value: BASE_SIDE,
                    label: t!("tool.regular_prism.option.base_side"),
                    tip: t!("tool.regular_prism.option.base_side_tip"),
                    icon: Some("base_side"),
                },
            ],
            saved: true,
            icon: None,
            swatch: None,
        };
        // From a side, the length is the side's and its ends the corners: no measure nor point.
        // From a side, « Mesure » and « Point » greyed ([`Round::option_enabled`]), Tab then
        // turning « Base ».
        vec![sides, offset_option(cx), fillet_option(cx), measure_option(cx, measure.into()), point, base]
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (SIDES, OptionValue::Count(n)) => self.sides = sides_of(Some(*n)),
            (POINT, OptionValue::Choice(v)) => self.side = v == SIDE && !self.by_side,
            (BASE, OptionValue::Choice(v)) => self.set_by_side(v == BASE_SIDE),
            (FILLET, OptionValue::Length(r)) => self.fillet = *r,
            _ => {}
        }
    }

    /// Its sides' (6).
    fn option_default(&self, key: &str) -> Option<f64> {
        (key == SIDES).then_some(DEFAULT_SIDES as f64)
    }

    /// `6s` its sides (OCL's segments), `3x` its offset, `5r` its fillet.
    fn length_suffix(&self, suffix: char) -> Option<&'static str> {
        match suffix {
            's' => Some(SIDES),
            'x' => Some(OFFSET),
            'r' => Some(FILLET),
            _ => None,
        }
    }

    fn hint_center(&self) -> String {
        if self.by_side {
            t!("tool.regular_prism.hint.side_start", alt_key = alt_key())
        } else {
            t!("tool.regular_prism.hint.center", copy_key = copy_key(), alt_key = alt_key())
        }
    }

    fn hint_rim(&self) -> String {
        let (list, length) = (super::super::list_separator(), self.length_names().1);
        if self.side {
            t!("tool.regular_prism.hint.side", length = length, list = list)
        } else {
            t!("tool.regular_prism.hint.corner", length = length, list = list)
        }
    }

    fn hint_again(&self) -> String {
        t!("tool.regular_prism.hint.again", length = self.length_names().1, list = super::super::list_separator())
    }

    fn vcb_rim(&self) -> String {
        self.length_names().0
    }

    fn vcb_height(&self) -> String {
        t!("tool.cylinder.vcb.height")
    }

    fn say_empty(&self) -> String {
        t!("tool.regular_prism.say.empty")
    }

    fn say_zero(&self) -> String {
        t!("tool.cylinder.say.zero_radius")
    }
}
