//! The round base: what Cylinder and Regular prism share (docs/tools/regular-prism.md), after
//! OpenCutList's `SmartDrawCircleActionHandler` — the centre, a point on the rim, then the
//! height; the rim snapped to the axes through the centre, its length measured as the shape says
//! (« Mesure », Tab), a value typed after the shape made taken by it. Each shape ([`Round`])
//! keeps its outline, its options past the measure, its texts and what it makes, with no test of
//! a mode.

use super::*;

/// A shape drawn from its centre and a point on its rim: its outline and what it makes.
pub trait Round: Default {
    fn kind(&self) -> ToolKind;
    /// Its options read again from the editor's (each input).
    fn read(&mut self, cx: &Cx<'_>);
    /// The base's length shown and typed for a rim at `r` from the centre.
    fn across(&self, r: f64) -> f64;
    /// Is that length measured through the centre (a diameter), not from it?
    fn whole(&self) -> bool;
    /// The outline drawn (`made` false: the rim's, as clicked) or made (`made`: moved by the
    /// offset `off`, rounded), about the centre, the rim at `rim` (local): `None` when nothing is
    /// left of it.
    fn outline(&self, rim: DVec2, off: f64, made: bool) -> Option<Vec<Corner>>;
    /// Where the height step draws the sides along the height, on the outline made `p`.
    fn verticals(&self, p: &[Corner]) -> Vec<DVec2>;
    /// The gauge at the cursor before the first click, `w` across: the outline drawn and the
    /// one made (the offset `off` and a fillet shown by their signs, not their sizes).
    fn gauge(&self, w: f64, off: f64) -> (Vec<Corner>, Vec<Corner>);
    /// What it makes, its centre at `origin`, the rim at `rim` (local), the offset `off`; else
    /// why not (the step stays).
    fn primitive(&self, origin: DVec3, rim: DVec2, off: f64) -> Result<Primitive, String>;
    /// Its options before the shared ones, the offset among them where it reads best.
    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption>;
    fn set_option(&mut self, key: &str, value: &OptionValue);
    fn length_suffix(&self, suffix: char) -> Option<&'static str>;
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
}

/// The measure option: what the base's length is (saved for each tool).
const MEASURE: &str = "measure";
const RADIUS: &str = "radius";
const DIAMETER: &str = "diameter";

#[derive(Default, Clone, Copy)]
enum RoundState {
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
}

/// The frame of a round base's centre: the plane the first step gives, its sides the usual ones
/// (the rim's direction is the cursor's).
fn center_frame(f: Frame) -> Frame {
    Frame::new(f.o, f.n, None)
}

/// The cursor's rim point `p` snapped onto the red, green or blue axis through the centre
/// (those lying in the plane) when it is drawn near it on screen; not on a plane seen nearly
/// edge on, where every point of it is near the cursor.
fn on_axis(cx: &Cx<'_>, px: DVec2, f: &Frame, p: DVec3) -> Option<DVec3> {
    if cx.axes_ray(px).dir.dot(f.n).abs() < EDGE_ON {
        return None;
    }
    [DVec3::X, DVec3::Y, DVec3::Z]
        .into_iter()
        .filter(|a| a.dot(f.n).abs() < SQUARE)
        .map(|a| f.o + a * (p - f.o).dot(a))
        .filter(|q| (*q - f.o).length() >= MIN)
        .filter_map(|q| Some((q, cx.camera.project(cx.to_world(q), cx.size)?.distance(px))))
        .filter(|&(_, d)| d <= SQUARE_PX)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(q, _)| q)
}

/// The closed outline `p` in the plane of `f` at the height `z`: a polygon's sides each dashed
/// from its corners, a curve's along it.
fn stroke(d: &mut Drawer<'_>, f: &Frame, p: &[Corner], z: f64, color: [f32; 4], dash: bool) {
    // Its fillets as the arcs they make: the ring samples bulges only.
    let r = ring(d, f, &profile::rounded(p), z);
    if p.iter().all(|c| c.bulge == 0.0 && c.fillet == 0.0) {
        d.pen(pen(color, dash)).polygon(&r);
    } else {
        d.pen(pen(color, dash)).curve(&r, true);
    }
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
        // The plane drawn on, the primitive's XY: where its profile lies (docs/tools/prism.md).
        let (origin, placement) = if f.aligned() {
            (DVec3::new(f.o.x, f.o.y, z0), DAffine3::from_translation(DVec3::Z * f.o.z))
        } else {
            (DVec3::new(0.0, 0.0, z0), f.placement())
        };
        // The outline moved by the offset (measured as the diameter too: the outline moves).
        let primitive = match self.shape.primitive(origin, rim.truncate(), cx.length(OFFSET)) {
            Ok(Primitive::Prism { origin, profile, .. }) => Primitive::Prism { origin, profile, height: z1 - z0 },
            Ok(Primitive::Cylinder { origin, radius, .. }) => Primitive::Cylinder { origin, radius, height: z1 - z0 },
            Ok(p) => p,
            // Refused for its outline (a fillet too big): the step stays, to change it.
            Err(why) => return vec![super::super::refuse(why)],
        };
        self.state = RoundState::Center;
        let out = vec![self.first.add_part(cx, primitive, placement), Command::RememberHeight(z1 - z0)];
        keep_made(out, step, &mut self.made)
    }

    /// A value typed after the shape made (docs/tools/interaction.md#the-previous-tool): alone,
    /// its height; two, its base's length and height. Made again in its place, the height
    /// unsigned, going the way it was drawn.
    fn again(&mut self, before: Made<RoundState>, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        let (ToolInput::Value(VcbValue::Lengths(v)), RoundState::Height { f, rim, h }) = (input, before.step) else {
            self.made = Some(before);
            return Vec::new();
        };
        let whole_h = whole(h, self.pull_centered);
        let value = match v.as_slice() {
            [t] => {
                self.state = RoundState::Height { f, rim, h };
                vec![sign(whole_h) * t]
            }
            [r, t, ..] => {
                self.state = RoundState::Rim { f, rim };
                vec![r.abs(), sign(whole_h) * t]
            }
            [] => {
                self.made = Some(before);
                return Vec::new();
            }
        };
        let out = self.input(&ToolInput::Value(VcbValue::Lengths(value)), cx);
        self.state = RoundState::Center;
        made_again(out, before, &mut self.made)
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

impl<S: Round> Tool for RoundTool<S> {
    fn kind(&self) -> ToolKind {
        self.shape.kind()
    }

    /// OCL's pencil, then its `STATE_PULL`.
    fn cursor(&self, _cx: &Cx<'_>) -> Option<crate::tools::Cursor> {
        Some(if matches!(self.state, RoundState::Height { .. }) { crate::tools::Cursor::Pull } else { crate::tools::Cursor::PencilCircle })
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.pull_centered = cx.toggle(PULL_CENTERED);
        self.shape.read(cx);
        if let Some(before) = self.made.take() {
            return self.again(before, input, cx);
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
                    self.state = RoundState::Rim { f: center_frame(s.f), rim: DVec3::ZERO };
                    self.first.from_corner = false;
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
                if let Some((f, _)) = self.first.typed(v) {
                    self.state = RoundState::Rim { f: center_frame(f), rim: DVec3::ZERO };
                    self.first.from_corner = false;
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
        // The outline drawn (dashed when the one made differs: an offset, a fillet) and the one
        // made, solid, at the heights `zs`.
        let outlines = |d: &mut Drawer<'_>, f: &Frame, rim: DVec3, zs: &[f64]| {
            let color = plane_color(cx, f);
            let drawn = self.shape.outline(rim.truncate(), 0.0, false);
            let made = self.shape.outline(rim.truncate(), off, true);
            let changed = drawn != made;
            for &z in zs {
                if let Some(p) = &drawn {
                    stroke(d, f, p, z, color, changed);
                }
                if changed && let Some(p) = &made {
                    stroke(d, f, p, z, color, false);
                }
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
                    let (color, changed) = (plane_color(cx, &f), drawn != made);
                    stroke(d, &f, &drawn, 0.0, color, changed);
                    if changed {
                        stroke(d, &f, &made, 0.0, color, false);
                    }
                }
                self.first.preview(d);
            }
            RoundState::Rim { f, rim } => {
                let made = outlines(d, &f, rim, &[0.0]);
                body = made.and_then(|p| body_ghost(cx, &f, &p, None));
                d.mark(f.o);
                // Measured across: the whole length, through the centre.
                let (o, p) = (if self.shape.whole() { f.at(-rim) } else { f.o }, f.at(rim));
                let color = axis_color(p - o).unwrap_or(INK);
                d.pen(Pen::dimension(color)).line(o, p).length(o, p, color, Some(0));
            }
            RoundState::Height { f, rim, h } => {
                let (z0, z1) = span(h, self.pull_centered);
                let made = outlines(d, &f, rim, &[z0, z1]);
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

    fn status(&self) -> String {
        if self.made.is_some() {
            return self.shape.hint_again();
        }
        match self.state {
            RoundState::Center => self.shape.hint_center(),
            RoundState::Rim { .. } => self.shape.hint_rim(),
            RoundState::Height { .. } => t!("tool.shape.hint.height", copy_key = copy_key()),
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
        }
    }

    fn busy(&self) -> bool {
        !matches!(self.state, RoundState::Center)
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let mut options = self.shape.options(cx);
        options.extend(shared_options(cx, &self.first));
        options.extend(part_options(cx, &self.first));
        options
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (PULL_CENTERED, OptionValue::Toggle(on)) => self.pull_centered = *on,
            (FROM_CORNER, OptionValue::Toggle(on)) => self.first.from_corner = *on,
            _ => self.shape.set_option(key, value),
        }
    }

    fn length_suffix(&self, suffix: char) -> Option<&'static str> {
        self.shape.length_suffix(suffix)
    }

    fn option_default(&self, key: &str) -> Option<f64> {
        (key == SIDES).then_some(DEFAULT_SIDES as f64)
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
            RoundState::Height { f, rim, .. } => RoundState::Rim { f, rim },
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
    /// Measured across, not from the centre ([`MEASURE`], as the editor last gave it).
    diameter: bool,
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

    fn read(&mut self, cx: &Cx<'_>) {
        self.diameter = cx.choice(MEASURE) == Some(DIAMETER);
    }

    fn across(&self, r: f64) -> f64 {
        if self.diameter { 2.0 * r } else { r }
    }

    fn whole(&self) -> bool {
        self.diameter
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

    fn primitive(&self, origin: DVec3, rim: DVec2, off: f64) -> Result<Primitive, String> {
        let radius = rim.length() + off;
        if radius < MIN {
            return Err(t!("tool.shape.say.offset_empty"));
        }
        Ok(Primitive::Cylinder { origin, radius, height: 0.0 })
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let choices = radius_diameter(t!("tool.cylinder.option.radius_tip"), t!("tool.cylinder.option.diameter_tip"));
        vec![offset_option(cx), measure_option(cx, choices.into())]
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        if let (MEASURE, OptionValue::Choice(v)) = (key, value) {
            self.diameter = v == DIAMETER;
        }
    }

    fn length_suffix(&self, _suffix: char) -> Option<&'static str> {
        None
    }

    fn hint_center(&self) -> String {
        t!("tool.cylinder.hint.center", copy_key = copy_key(), alt_key = alt_key())
    }

    fn hint_rim(&self) -> String {
        let list = super::super::list_separator();
        if self.diameter { t!("tool.cylinder.hint.diameter", list = list) } else { t!("tool.cylinder.hint.radius", list = list) }
    }

    fn hint_again(&self) -> String {
        let list = super::super::list_separator();
        if self.diameter { t!("tool.cylinder.hint.again_diameter", list = list) } else { t!("tool.cylinder.hint.again", list = list) }
    }

    fn vcb_rim(&self) -> String {
        if self.diameter { t!("tool.cylinder.vcb.diameter") } else { t!("tool.cylinder.vcb.radius") }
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
    diameter: bool,
    /// The rim point is a side's middle, not a corner.
    side: bool,
    fillet: f64,
}

impl Default for Polygon {
    fn default() -> Self {
        Polygon { sides: DEFAULT_SIDES, diameter: false, side: false, fillet: 0.0 }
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

    /// What the length typed measures, as a box's label and as said in a hint.
    fn length_names(&self) -> (String, String) {
        match (self.side, self.diameter) {
            (false, false) => (t!("tool.cylinder.vcb.radius"), t!("tool.regular_prism.length.radius")),
            (false, true) => (t!("tool.cylinder.vcb.diameter"), t!("tool.regular_prism.length.diameter")),
            (true, false) => (t!("tool.regular_prism.vcb.to_flat"), t!("tool.regular_prism.length.to_flat")),
            (true, true) => (t!("tool.regular_prism.vcb.across_flats"), t!("tool.regular_prism.length.across_flats")),
        }
    }
}

impl Round for Polygon {
    fn kind(&self) -> ToolKind {
        ToolKind::RegularPrism
    }

    fn read(&mut self, cx: &Cx<'_>) {
        self.sides = cx.count(SIDES).unwrap_or(DEFAULT_SIDES).clamp(MIN_SIDES, MAX_SIDES);
        self.diameter = cx.choice(MEASURE) == Some(DIAMETER);
        self.side = cx.choice(POINT) == Some(SIDE);
        self.fillet = cx.length(FILLET);
    }

    fn across(&self, r: f64) -> f64 {
        if self.diameter { 2.0 * r } else { r }
    }

    fn whole(&self) -> bool {
        self.diameter
    }

    fn outline(&self, rim: DVec2, off: f64, made: bool) -> Option<Vec<Corner>> {
        let a = self.apothem(rim.length()) + if made { off } else { 0.0 };
        if a < MIN {
            return None;
        }
        let p = profile::polygon(&self.corners(rim, a));
        // A fillet too big draws sharp: the click is refused (`primitive`).
        Some(if made && self.fillet > 0.0 && self.fillet < a { profile::with_fillets(&p, self.fillet) } else { p })
    }

    /// Its corners, or both ends of each rounded one.
    fn verticals(&self, p: &[Corner]) -> Vec<DVec2> {
        profile::rounded(p).iter().map(|c| c.p).collect()
    }

    fn gauge(&self, w: f64, off: f64) -> (Vec<Corner>, Vec<Corner>) {
        let fillet = if self.fillet > 0.0 { GAUGE_FILLET * w } else { 0.0 };
        let drawn = profile::polygon(&Polygon { side: false, ..*self }.corners(DVec2::X, w / 2.0 * self.half().cos()));
        (drawn.clone(), gauge_made(drawn, off, fillet))
    }

    fn primitive(&self, origin: DVec3, rim: DVec2, off: f64) -> Result<Primitive, String> {
        let a = self.apothem(rim.length()) + off;
        if a < MIN {
            return Err(t!("tool.shape.say.offset_empty"));
        }
        // A fillet as large as the apothem leaves no side: a circle, the cylinder's.
        if self.fillet >= a - MIN {
            return Err(t!("tool.regular_prism.say.fillet_too_big"));
        }
        let profile = profile::polygon(&self.corners(rim, a));
        let profile = if self.fillet > 0.0 { profile::with_fillets(&profile, self.fillet) } else { profile };
        Ok(Primitive::Prism { origin, profile, height: 0.0 })
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let sides = ToolOption {
            key: SIDES,
            label: t!("tool.regular_prism.option.sides"),
            tip: t!("tool.regular_prism.option.sides_tip"),
            value: OptionValue::Count(cx.count(SIDES).unwrap_or(DEFAULT_SIDES).clamp(MIN_SIDES, MAX_SIDES)),
            choices: Vec::new(),
            saved: true,
            icon: None,
            swatch: None,
        };
        let measure = radius_diameter(t!("tool.regular_prism.option.radius_tip"), t!("tool.regular_prism.option.diameter_tip"));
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
        vec![sides, offset_option(cx), fillet_option(cx), measure_option(cx, measure.into()), point]
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (SIDES, OptionValue::Count(n)) => self.sides = (*n).clamp(MIN_SIDES, MAX_SIDES),
            (MEASURE, OptionValue::Choice(v)) => self.diameter = v == DIAMETER,
            (POINT, OptionValue::Choice(v)) => self.side = v == SIDE,
            (FILLET, OptionValue::Length(r)) => self.fillet = *r,
            _ => {}
        }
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
        t!("tool.regular_prism.hint.center", copy_key = copy_key(), alt_key = alt_key())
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
