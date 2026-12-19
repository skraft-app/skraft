//! The app's side of the control protocol (docs/control-protocol.md), whatever carries
//! the requests — the desktop's loopback server, the page's `window.skraft`: who asked
//! ([`Asker`]), what waits for a later frame (`app.wait`, a real input taken in, a window's
//! screenshot), the real egui events fed one frame at a time (`ui.*`), the status bar's
//! messages.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use skraft_control::params::{UiButton, UiMods, WaitParams};
use skraft_control::{Call, Outcome};
use skraft_tools::journal::Origin;
use web_time::Instant;

/// A request and where its answer goes.
pub struct Asker {
    pub call: Call,
    reply: Box<dyn FnOnce(Outcome)>,
}

impl Asker {
    pub fn new(call: Call, reply: impl FnOnce(Outcome) + 'static) -> Self {
        Asker { call, reply: Box::new(reply) }
    }

    pub fn answer(self, outcome: Outcome) {
        (self.reply)(outcome)
    }
}

/// A `tool.input` call waiting for the kernel between two of its inputs
/// ([`skraft_control::editor::ToolInputRun`]): taken up again at the frame the editor is idle,
/// refused at its deadline.
pub struct Inputting {
    pub asker: Asker,
    pub run: skraft_control::editor::ToolInputRun,
    pub deadline: Instant,
}

/// An `app.wait` not met yet: answered at the frame that meets it, or at its deadline.
pub struct Waiting {
    pub asker: Asker,
    pub params: WaitParams,
    pub deadline: Instant,
}

/// The events of one frame, the modifiers held during it, the client that asked for them,
/// files carried over the window or dropped on it (`ui.drop`).
struct Frame {
    events: Vec<egui::Event>,
    modifiers: egui::Modifiers,
    client: Option<String>,
    files: Option<Files>,
}

/// What `ui.drop` does to the files over the window in a frame.
enum Files {
    /// These hover it from now on (none: taken away).
    Hover(Vec<PathBuf>),
    /// These are let go on it.
    Drop(Vec<PathBuf>),
}

/// A file `ui.drop` lets go on the window, read from its path as the system's.
#[derive(Debug)]
struct PathFile(PathBuf);

impl egui::DroppedFile for PathFile {
    fn path(&self) -> &Path {
        &self.0
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }

    #[cfg(target_arch = "wasm32")]
    fn bytes_async(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, String>> + '_>> {
        Box::pin(async { Err("no files on the web".to_owned()) })
    }
}

/// A `ui.*` request whose events are queued: answered once the frame after its last one has
/// begun (its events then taken in by the widgets).
struct Taking {
    asker: Asker,
    /// Its last frame's number among those queued.
    ticket: u64,
    /// The frame its last events were fed to.
    fed_at: Option<u64>,
}

/// Whether a window event is a person's input (the pointer, the keyboard, the wheel), not
/// the window's own (focus, a screenshot).
fn is_input(e: &egui::Event) -> bool {
    use egui::Event as E;
    matches!(
        e,
        E::PointerMoved(_)
            | E::MouseMoved(_)
            | E::PointerButton { .. }
            | E::PointerGone
            | E::Key { .. }
            | E::Text(_)
            | E::MouseWheel { .. }
            | E::Zoom(_)
            | E::Rotate(_)
            | E::Touch { .. }
            | E::Copy
            | E::Cut
            | E::Paste(_)
            | E::Ime(_)
    )
}

/// The messages kept.
const MESSAGES: usize = 200;

/// A message of the status bar, when it was first shown (ms since the app started).
pub struct Message {
    pub text: String,
    pub ms: f64,
}

pub struct Driving {
    start: Instant,
    /// The frame running (counted from 1 by [`Driving::frame_start`]).
    pub frame: u64,
    pub waiting: Vec<Waiting>,
    /// The `tool.input` calls waiting for the kernel.
    pub inputting: Vec<Inputting>,
    queue: VecDeque<Frame>,
    queued: u64,
    fed: u64,
    /// The modifiers the queued frames hold now.
    held: egui::Modifiers,
    /// Who caused this frame's input: the client whose events were fed to it, the user if
    /// they gave any, else whoever did last (a frame with no input — a tool following the
    /// pointer where the pilot left it — goes on with the last one's).
    origin: Origin,
    taking: Vec<Taking>,
    /// The files `ui.drop` left hovering the window.
    hovering: Vec<PathBuf>,
    /// The window's screenshot asked for, and the image once there.
    shot: Vec<Asker>,
    image: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    pub messages: VecDeque<Message>,
}

impl Default for Driving {
    fn default() -> Self {
        Driving {
            start: Instant::now(),
            frame: 0,
            waiting: Vec::new(),
            inputting: Vec::new(),
            queue: VecDeque::new(),
            queued: 0,
            fed: 0,
            held: egui::Modifiers::NONE,
            origin: Origin::User,
            taking: Vec::new(),
            hovering: Vec::new(),
            shot: Vec::new(),
            image: Arc::new(Mutex::new(None)),
            messages: VecDeque::new(),
        }
    }
}

impl Driving {
    pub fn frame_start(&mut self) {
        self.frame += 1;
    }

    /// Is anything waiting for a frame (frames must follow)?
    pub fn busy(&self) -> bool {
        !self.queue.is_empty() || !self.taking.is_empty() || !self.waiting.is_empty() || !self.inputting.is_empty() || !self.shot.is_empty()
    }

    /// Who caused this frame's input (the journal's entries): a client of the channel whose
    /// real events were fed to it, else the user.
    pub fn origin(&self) -> Origin {
        self.origin.clone()
    }

    /// The user acted other than through the window's events (the native menu bar, a file
    /// the system opens): what follows is theirs. Native only: the web has neither.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn user_acted(&mut self) {
        self.origin = Origin::User;
    }

    /// Queues `frames` of events for `asker`, answered once taken in.
    pub fn take_in(&mut self, asker: Asker, frames: Vec<(Vec<egui::Event>, egui::Modifiers)>) {
        for (events, modifiers) in frames {
            self.queue.push_back(Frame { events, modifiers, client: asker.call.client.clone(), files: None });
            self.queued += 1;
        }
        self.taking.push(Taking { asker, ticket: self.queued, fed_at: None });
    }

    /// Queues `ui.drop` for `asker`: `paths` hovering the window `hover` frames (at least one),
    /// then let go on it unless not `drop`; no path: the files hovering taken away.
    pub fn take_files(&mut self, asker: Asker, paths: Vec<PathBuf>, hover: usize, drop: bool) {
        let client = asker.call.client.clone();
        let frame = |files| Frame { events: Vec::new(), modifiers: self.held, client: client.clone(), files: Some(files) };
        let mut frames: Vec<Frame> = (0..hover.max(1)).map(|_| frame(Files::Hover(paths.clone()))).collect();
        if drop && !paths.is_empty() {
            frames.push(frame(Files::Drop(paths)));
        }
        self.queued += frames.len() as u64;
        self.queue.extend(frames);
        self.taking.push(Taking { asker, ticket: self.queued, fed_at: None });
    }

    /// Feeds the next frame's events to egui (`raw_input_hook`): the next queued frame, its
    /// modifiers pressed first when they change (egui follows them by events), let go once
    /// the queue is empty.
    pub fn feed(&mut self, raw: &mut egui::RawInput) {
        if raw.events.iter().any(is_input) {
            self.origin = Origin::User;
        }
        let Some(f) = self.queue.pop_front() else {
            if self.held != egui::Modifiers::NONE {
                self.held = egui::Modifiers::NONE;
                raw.events.push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
            }
            self.feed_hovering(raw);
            return;
        };
        if f.modifiers != self.held {
            self.held = f.modifiers;
            raw.events.push(egui::Event::ModifiersChanged(f.modifiers));
        }
        raw.events.extend(f.events);
        match f.files {
            Some(Files::Hover(paths)) => self.hovering = paths,
            Some(Files::Drop(paths)) => {
                self.hovering.clear();
                raw.dropped_files.extend(paths.into_iter().map(|p| Arc::new(PathFile(p)) as egui::DroppedFileHandle));
            }
            None => {}
        }
        self.feed_hovering(raw);
        self.origin = Origin::control(f.client.as_deref());
        self.fed += 1;
        // The frame about to run takes them in.
        let next = self.frame + 1;
        for t in self.taking.iter_mut().filter(|t| t.fed_at.is_none() && t.ticket <= self.fed) {
            t.fed_at = Some(next);
        }
    }

    /// The files `ui.drop` left hovering, as the system says them every frame.
    fn feed_hovering(&self, raw: &mut egui::RawInput) {
        if !self.hovering.is_empty() {
            raw.hovered_files = self.hovering.iter().map(|p| egui::HoveredFile { path: Some(p.clone()), mime: String::new() }).collect();
        }
    }

    /// The requests whose events a frame before this one took in: to answer now.
    pub fn taken(&mut self) -> Vec<Asker> {
        let frame = self.frame;
        let (done, left): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.taking).into_iter().partition(|t| t.fed_at.is_some_and(|f| f < frame));
        self.taking = left;
        done.into_iter().map(|t| t.asker).collect()
    }

    /// Asks egui for the window's image, for `asker`.
    pub fn screenshot(&mut self, ctx: &egui::Context, asker: Asker) {
        if self.shot.is_empty() {
            let slot = self.image.clone();
            let ctx2 = ctx.clone();
            ctx.request_screenshot(move |image| {
                if let Ok(mut s) = slot.lock() {
                    *s = Some(image);
                }
                ctx2.request_repaint();
            });
        }
        self.shot.push(asker);
    }

    /// The window's image, once it came, and who asked for it.
    pub fn screenshot_taken(&mut self) -> Option<(Arc<egui::ColorImage>, Vec<Asker>)> {
        let image = self.image.lock().ok()?.take()?;
        Some((image, std::mem::take(&mut self.shot)))
    }

    /// The status bar shows `text`: kept when it changed.
    pub fn message(&mut self, text: &str) {
        if text.is_empty() || self.messages.back().is_some_and(|m| m.text == text) {
            return;
        }
        if self.messages.len() == MESSAGES {
            self.messages.pop_front();
        }
        self.messages.push_back(Message { text: text.to_owned(), ms: self.start.elapsed().as_secs_f64() * 1000.0 });
    }
}

pub fn modifiers(m: &UiMods) -> egui::Modifiers {
    egui::Modifiers {
        alt: m.alt,
        ctrl: m.ctrl,
        shift: m.shift,
        mac_cmd: m.command && cfg!(target_os = "macos"),
        command: m.command || m.ctrl,
    }
}

pub fn button(b: UiButton) -> egui::PointerButton {
    match b {
        UiButton::Left => egui::PointerButton::Primary,
        UiButton::Right => egui::PointerButton::Secondary,
        UiButton::Middle => egui::PointerButton::Middle,
        UiButton::Back => egui::PointerButton::Extra1,
        UiButton::Forward => egui::PointerButton::Extra2,
    }
}

/// A click's frames at `pos`: the pointer moved there, pressed, let go (twice for a double).
pub fn click(pos: egui::Pos2, b: UiButton, double: bool, mods: egui::Modifiers) -> Vec<(Vec<egui::Event>, egui::Modifiers)> {
    let press = |pressed| egui::Event::PointerButton { pos, button: button(b), pressed, modifiers: mods };
    let mut frames = vec![(vec![egui::Event::PointerMoved(pos)], mods)];
    for _ in 0..if double { 2 } else { 1 } {
        frames.push((vec![press(true)], mods));
        frames.push((vec![press(false)], mods));
    }
    frames
}

/// A drag's frames: moved to `from`, pressed, moved in `steps` to `to`, let go.
pub fn drag(
    from: egui::Pos2,
    to: egui::Pos2,
    steps: usize,
    b: UiButton,
    mods: egui::Modifiers,
) -> Vec<(Vec<egui::Event>, egui::Modifiers)> {
    let press = |pos, pressed| egui::Event::PointerButton { pos, button: button(b), pressed, modifiers: mods };
    let mut frames = vec![(vec![egui::Event::PointerMoved(from)], mods), (vec![press(from, true)], mods)];
    for k in 1..=steps {
        frames.push((vec![egui::Event::PointerMoved(from.lerp(to, k as f32 / steps as f32))], mods));
    }
    frames.push((vec![press(to, false)], mods));
    frames
}

/// A touch's frames (docs/ui/touch.md): each finger comes down a frame after the one before,
/// they all move in `steps` together, then lift in the reverse order, the first one last. The
/// first finger also moves and presses the pointer, as egui-winit and eframe's web runner
/// emulate it — the viewport has to tell that pointer from a mouse's.
pub fn touch(fingers: &[(egui::Pos2, egui::Pos2)], steps: usize, press: bool, lift: bool) -> Vec<(Vec<egui::Event>, egui::Modifiers)> {
    let none = egui::Modifiers::NONE;
    let at = |i: usize, k: usize| {
        let (from, to) = fingers[i];
        if steps == 0 { to } else { from.lerp(to, k as f32 / steps as f32) }
    };
    let touch = |i: usize, phase, pos| egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(i as u64 + 1),
        phase,
        pos,
        force: None,
    };
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: none };
    let mut frames = Vec::new();
    for (i, &(from, _)) in fingers.iter().enumerate().filter(|_| press) {
        let mut events = vec![touch(i, egui::TouchPhase::Start, from)];
        if i == 0 {
            events.extend([egui::Event::PointerMoved(from), button(from, true)]);
        }
        frames.push((events, none));
    }
    for k in 1..=steps {
        let mut events: Vec<_> = (0..fingers.len()).map(|i| touch(i, egui::TouchPhase::Move, at(i, k))).collect();
        if !fingers.is_empty() {
            events.push(egui::Event::PointerMoved(at(0, k)));
        }
        frames.push((events, none));
    }
    for i in (0..fingers.len()).rev().filter(|_| lift) {
        let end = at(i, steps);
        let mut events = vec![touch(i, egui::TouchPhase::End, end)];
        if i == 0 {
            events.extend([button(end, false), egui::Event::PointerGone]);
        }
        frames.push((events, none));
    }
    frames
}

/// RGBA rows to a PNG.
pub fn png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, width, height);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().and_then(|mut w| w.write_image_data(rgba)).map_err(|e| e.to_string())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asker(answered: &std::rc::Rc<std::cell::Cell<bool>>) -> Asker {
        let a = answered.clone();
        Asker::new(Call::new("ui.click", serde_json::Value::Null), move |_| a.set(true))
    }

    #[test]
    fn a_request_is_answered_the_frame_after_its_last_events() {
        let mut d = Driving::default();
        let done = std::rc::Rc::new(std::cell::Cell::new(false));
        d.take_in(asker(&done), click(egui::pos2(5.0, 5.0), UiButton::Left, false, egui::Modifiers::NONE));
        let mut frames = 0;
        while d.busy() {
            let mut raw = egui::RawInput::default();
            d.feed(&mut raw);
            d.frame_start();
            for a in d.taken() {
                a.answer(Ok(skraft_control::Answer::Json(serde_json::Value::Null)));
            }
            frames += 1;
            assert!(frames < 10);
            // Not before its three frames went through.
            assert_eq!(done.get(), frames > 3, "frame {frames}");
        }
        assert_eq!(frames, 4);
    }

    #[test]
    fn files_hover_their_frames_then_drop_or_stay() {
        let oak = PathBuf::from("/tmp/oak.jpg");
        let frame = |d: &mut Driving| {
            let mut raw = egui::RawInput::default();
            d.feed(&mut raw);
            (raw.hovered_files.len(), raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect::<Vec<_>>())
        };
        let done = std::rc::Rc::new(std::cell::Cell::new(false));
        let mut d = Driving::default();
        d.take_files(asker(&done), vec![oak.clone()], 2, true);
        assert_eq!(frame(&mut d), (1, vec![]));
        assert_eq!(frame(&mut d), (1, vec![]));
        // Let go: dropped, no longer hovering.
        assert_eq!(frame(&mut d), (0, vec![oak.clone()]));
        assert_eq!(frame(&mut d), (0, vec![]));
        // Left hovering frame after frame, then taken away.
        d.take_files(asker(&done), vec![oak], 1, false);
        for _ in 0..3 {
            assert_eq!(frame(&mut d), (1, vec![]));
        }
        d.take_files(asker(&done), Vec::new(), 1, true);
        assert_eq!(frame(&mut d), (0, vec![]));
    }

    #[test]
    fn a_touch_presses_the_pointer_with_its_first_finger_only() {
        let (a, b) = (egui::pos2(0.0, 0.0), egui::pos2(10.0, 0.0));
        let frames = touch(&[(a, a + egui::vec2(0.0, 5.0)), (b, b)], 2, true, true);
        // Down one after the other, two moves, lifted the second first.
        assert_eq!(frames.len(), 2 + 2 + 2);
        let presses: Vec<(usize, bool)> = frames
            .iter()
            .enumerate()
            .flat_map(|(i, (events, _))| {
                events.iter().filter_map(move |e| match e {
                    egui::Event::PointerButton { pressed, .. } => Some((i, *pressed)),
                    _ => None,
                })
            })
            .collect();
        assert_eq!(presses, [(0, true), (5, false)]);
        let starts =
            |i: usize| frames[i].0.iter().filter(|e| matches!(e, egui::Event::Touch { phase: egui::TouchPhase::Start, .. })).count();
        assert_eq!((starts(0), starts(1)), (1, 1));
        assert!(matches!(frames[5].0.last(), Some(egui::Event::PointerGone)));
        // Held, then lifted by a second call: the two halves of the same touch.
        let held = touch(&[(a, b)], 2, true, false);
        let lifted = touch(&[(b, b)], 0, false, true);
        assert_eq!((held.len(), lifted.len()), (1 + 2, 1));
    }

    #[test]
    fn a_screenshot_is_a_png() {
        let bytes = png(2, 1, &[255, 0, 0, 255, 0, 255, 0, 255]).unwrap();
        assert_eq!(&bytes[1..4], b"PNG");
    }

    #[test]
    fn messages_are_kept_when_they_change() {
        let mut d = Driving::default();
        d.message("a");
        d.message("a");
        d.message("");
        d.message("b");
        assert_eq!(d.messages.iter().map(|m| m.text.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    }
}
