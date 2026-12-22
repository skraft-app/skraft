//! Serving the control channel (docs/control-protocol.md).

use super::*;

impl SkraftApp {
    /// Switches the control channel on or off, and remembers it (the preference): from the
    /// command, the preferences, the title bar's mark.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn set_remote(&mut self, on: bool) {
        self.prefs.remote_control = on;
        if let Err(e) = self.remote.set(on) {
            self.toasts.push(Note::error(t!("toast.control_failed"), e));
        }
    }

    /// Answers the control channel's requests (desktop, when it is on): the editor's methods
    /// through `skraft_control::editor`, the window's here; an `app.wait` not met yet waits
    /// for a later frame.
    pub(super) fn serve_control(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        // Desktop: the loopback server's requests.
        #[cfg(not(target_arch = "wasm32"))]
        let askers: Vec<crate::system::driving::Asker> = {
            crate::kit::handles::set_enabled(self.remote.is_on());
            match self.remote.control() {
                Some(c) => c
                    .take()
                    .into_iter()
                    .map(|p| {
                        let call = p.call.clone();
                        crate::system::driving::Asker::new(call, move |o| p.answer(o))
                    })
                    .collect(),
                None => Vec::new(),
            }
        };
        // Web: the page's calls (`window.skraft`).
        #[cfg(target_arch = "wasm32")]
        let askers = {
            crate::kit::handles::set_enabled(crate::system::web::used());
            crate::system::web::take()
        };
        for asker in askers {
            let client = asker.call.client.clone();
            self.as_client(client.as_deref(), |app| app.serve(asker, ctx, frame));
        }
        self.answer_waits();
        #[cfg(not(target_arch = "wasm32"))]
        self.answer_framed_shots(ctx, frame);
        // Frames go on while something waits: an idle window draws none.
        if self.driving.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }

    /// Runs `f` as the control channel's `client`: what a call does is its client's (the
    /// journal says so), whatever this frame's input; the frame's origin back after.
    fn as_client<R>(&mut self, client: Option<&str>, f: impl FnOnce(&mut Self) -> R) -> R {
        let origin = self.driving.origin();
        self.set_origin(&skraft_tools::journal::Origin::control(client));
        let r = f(self);
        self.set_origin(&origin);
        r
    }

    /// Who causes what the documents go through from now on (their journals).
    pub(super) fn set_origin(&mut self, origin: &skraft_tools::journal::Origin) {
        for d in self.docs.iter_mut() {
            d.editor.set_origin(origin.clone());
        }
    }

    /// The user acted other than through the window's events (the native menu bar, a file
    /// the system opens): the journal notes what follows as theirs. Native only: the web has
    /// neither.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn user_acted(&mut self) {
        self.driving.user_acted();
        self.set_origin(&skraft_tools::journal::Origin::User);
    }

    /// Takes one request: answered now, or once a later frame has what it waits for.
    fn serve(&mut self, asker: crate::system::driving::Asker, ctx: &egui::Context, frame: &eframe::Frame) {
        use skraft_control::Error;
        use skraft_control::params::{UiDragParams, UiKeyParams, UiPointerParams, UiScrollParams, UiTextParams, UiTouchParams, WaitParams};
        let call = &asker.call;
        // Real input and the window's image need a frame drawn, which a hidden window has not
        // (`App::logic`): said at once rather than after the server's wait.
        if (call.method.starts_with("ui.") && call.method != "ui.handles" && call.method != "ui.messages")
            && ctx.input(|i| i.viewport().visible() == Some(false))
        {
            let error = format!("{}: the window is hidden (minimized or covered): show it first", call.method);
            asker.answer(Err(Error::Unavailable(error)));
            return;
        }
        let frames = match call.method.as_str() {
            "app.wait" => match call.params::<WaitParams>() {
                Ok(params) => {
                    let deadline = web_time::Instant::now() + params.timeout();
                    self.driving.waiting.push(crate::system::driving::Waiting { asker, params, deadline });
                    return;
                }
                Err(e) => Err(e),
            },
            // Its inputs given as the editor gets idle, the next ones in a later frame.
            "tool.input" => match call.params::<skraft_control::params::ToolInputParams>() {
                Ok(params) => {
                    let deadline = web_time::Instant::now() + skraft_control::editor::TOOL_INPUT_WAIT;
                    let run = skraft_control::editor::ToolInputRun::new(params);
                    self.go_on_inputting(crate::system::driving::Inputting { asker, run, deadline });
                    return;
                }
                Err(e) => Err(e),
            },
            "ui.screenshot" => {
                self.driving.screenshot(ctx, asker);
                return;
            }
            "ui.drop" => match ui_drop_paths(call) {
                Ok((paths, hover, drop)) => {
                    self.driving.take_files(asker, paths, hover, drop);
                    return;
                }
                Err(e) => Err(e),
            },
            // The web draws the viewport in the window's canvas: the window's image.
            #[cfg(target_arch = "wasm32")]
            "app.screenshot" => match call.params::<skraft_control::params::ScreenshotParams>() {
                Ok(p) if p.size.is_none() => {
                    self.driving.screenshot(ctx, asker);
                    return;
                }
                Ok(_) => Err(Error::Unavailable("app.screenshot: `size` is the desktop's".into())),
                Err(e) => Err(e),
            },
            // At a size: rendered off screen, answered once read back (`answer_framed_shots`).
            #[cfg(not(target_arch = "wasm32"))]
            "app.screenshot" => match call.params::<skraft_control::params::ScreenshotParams>() {
                Ok(skraft_control::params::ScreenshotParams { size: Some(size) }) => {
                    match self.start_framed_shot(size, ctx, frame) {
                        Ok(shot) => self.framed_shots.push((asker, shot)),
                        Err(e) => asker.answer(Err(e)),
                    }
                    return;
                }
                Ok(_) => {
                    let outcome = self.control_call(call, ctx, frame);
                    asker.answer(outcome);
                    return;
                }
                Err(e) => Err(e),
            },
            "ui.click" | "ui.move" => call.params::<UiPointerParams>().and_then(|p| {
                let pos = self.ui_where(&p.at)?;
                let mods = crate::system::driving::modifiers(&p.mods);
                Ok(match call.method.as_str() {
                    "ui.click" => crate::system::driving::click(pos, p.button, p.double, mods),
                    _ => vec![(vec![egui::Event::PointerMoved(pos)], mods)],
                })
            }),
            "ui.drag" => call.params::<UiDragParams>().and_then(|p| {
                let (from, to) = (self.ui_where(&p.from)?, self.ui_where(&p.to)?);
                Ok(crate::system::driving::drag(
                    from,
                    to,
                    p.steps.unwrap_or(8).clamp(1, 1000),
                    p.button,
                    crate::system::driving::modifiers(&p.mods),
                ))
            }),
            "ui.touch" => call.params::<UiTouchParams>().and_then(|p| {
                if p.fingers.is_empty() {
                    return Err(Error::BadParams("no finger".into()));
                }
                let fingers = p
                    .fingers
                    .iter()
                    .map(|f| {
                        let from = self.ui_where(&f.from)?;
                        Ok((from, f.to.as_ref().map(|t| self.ui_where(t)).transpose()?.unwrap_or(from)))
                    })
                    .collect::<Result<Vec<_>, Error>>()?;
                let (press, lift) = (p.press.unwrap_or(true), p.lift.unwrap_or(true));
                Ok(crate::system::driving::touch(&fingers, p.steps.unwrap_or(8).min(1000), press, lift))
            }),
            "ui.key" => call.params::<UiKeyParams>().and_then(|p| {
                let key = egui::Key::from_name(&p.key)
                    .ok_or_else(|| Error::BadParams(format!("no key {:?} (egui's names: Escape, Enter, ArrowUp, A…)", p.key)))?;
                let mods = crate::system::driving::modifiers(&p.mods);
                let event = |pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: mods };
                Ok(match p.pressed {
                    Some(pressed) => vec![(vec![event(pressed)], mods)],
                    None => vec![(vec![event(true)], mods), (vec![event(false)], mods)],
                })
            }),
            "ui.text" => call.params::<UiTextParams>().map(|p| vec![(vec![egui::Event::Text(p.text)], egui::Modifiers::NONE)]),
            "ui.scroll" => call.params::<UiScrollParams>().and_then(|p| {
                let pos = self.ui_where(&p.at)?;
                let mods = crate::system::driving::modifiers(&p.mods);
                let wheel = egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(p.delta[0], p.delta[1]),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: mods,
                };
                Ok(vec![(vec![egui::Event::PointerMoved(pos)], mods), (vec![wheel], mods)])
            }),
            _ => {
                let outcome = self.control_call(call, ctx, frame);
                asker.answer(outcome);
                return;
            }
        };
        match frames {
            Ok(frames) => self.driving.take_in(asker, frames),
            Err(e) => asker.answer(Err(e)),
        }
    }

    /// `app.screenshot` at `size` (docs/control-protocol.md): the active view rendered again
    /// off screen as « Capturer » renders it (docs/ui/capture.md), its frame the largest of the
    /// image's ratio centred in the view's free part, with no margin — zoom extents fills that
    /// part, a margin would cut what it framed; the theme's ground.
    #[cfg(not(target_arch = "wasm32"))]
    fn start_framed_shot(
        &mut self,
        size: [u32; 2],
        ctx: &egui::Context,
        frame: &eframe::Frame,
    ) -> Result<crate::workspaces::common::viewport::capture::Shot, skraft_control::Error> {
        use skraft_control::Error;
        use skraft_tools::tools::capture::{Background, CaptureRequest, ImageFormat};
        if size.iter().any(|s| !(16..=8192).contains(s)) {
            return Err(Error::BadParams(format!("app.screenshot: size {size:?}, 16 to 8192 a side")));
        }
        let state = frame.wgpu_render_state().ok_or_else(|| Error::Unavailable("no GPU to render on".into()))?;
        let d = self.docs.active().ok_or_else(|| Error::Failed("no document open".into()))?;
        let view = d.editor.viewport_size();
        let free = d.editor.free_area().unwrap_or((glam::DVec2::ZERO, view));
        let (ratio, room) = (f64::from(size[0]) / f64::from(size[1]), free.1 - free.0);
        let half =
            if room.x / room.y > ratio { glam::DVec2::new(room.y * ratio, room.y) } else { glam::DVec2::new(room.x, room.x / ratio) } / 2.0;
        let centre = (free.0 + free.1) / 2.0;
        let (min, max) = (centre - half, centre + half);
        let request = CaptureRequest { min, max, view, size, background: Background::Theme, format: ImageFormat::Png };
        self.viewport.start_shot(state, ctx, &d.editor, &self.theme, &request).ok_or_else(|| Error::Unavailable("nothing drawn yet".into()))
    }

    /// Answers the framed screenshots read back by now; frames go on while others are not.
    #[cfg(not(target_arch = "wasm32"))]
    fn answer_framed_shots(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let Some(state) = frame.wgpu_render_state() else { return };
        let mut i = 0;
        while i < self.framed_shots.len() {
            match self.framed_shots[i].1.poll(state) {
                None => i += 1,
                Some(result) => {
                    let (asker, _) = self.framed_shots.swap_remove(i);
                    let png = result.and_then(|image| crate::system::driving::png(image.width, image.height, &image.rgba));
                    asker.answer(png.map(skraft_control::Answer::Png).map_err(skraft_control::Error::Failed));
                }
            }
        }
        if !self.framed_shots.is_empty() {
            ctx.request_repaint();
        }
    }

    /// Where a real pointer event lands (window points): a point, a handle's centre, a world
    /// point's pixel in the viewport, a point of the shown sheet's paper.
    fn ui_where(&self, w: &skraft_control::params::UiWhere) -> Result<egui::Pos2, skraft_control::Error> {
        use skraft_control::Error;
        match (w.pos, &w.handle, w.at, w.paper) {
            (Some([x, y]), None, None, None) => Ok(egui::pos2(x, y)),
            (None, Some(name), None, None) => crate::kit::handles::find(name)
                .map(|h| h.rect.center())
                .ok_or_else(|| Error::Failed(format!("no handle {name:?} drawn (ui.handles lists them)"))),
            (None, None, Some(at), None) => {
                let view = crate::kit::handles::find("viewport").ok_or_else(|| Error::Failed("no viewport drawn".into()))?;
                let d = self.docs.active().ok_or_else(|| Error::Failed("no document open".into()))?;
                let px = d
                    .editor
                    .camera
                    .project(glam::DVec3::from_array(at), d.editor.viewport_size())
                    .ok_or_else(|| Error::Failed(format!("{at:?} is behind the camera")))?;
                Ok(view.rect.min + egui::vec2(px.x as f32, px.y as f32))
            }
            (None, None, None, Some([x, y])) => {
                // The paper's rect as last drawn, its millimetres spread over it (y up).
                let d = self.docs.active().ok_or_else(|| Error::Failed("no document open".into()))?;
                let sheet = d.sheet.shown(d.editor.document().drawing()).ok_or_else(|| Error::Failed("no sheet shown".into()))?;
                let name = format!("sheet_paper:{}", sheet.id.0);
                let page = crate::kit::handles::find(&name).ok_or_else(|| Error::Failed(format!("no handle {name:?} drawn")))?.rect;
                let (u, v) = (x / sheet.paper.width, y / sheet.paper.height);
                Ok(egui::pos2(page.left() + page.width() * u as f32, page.bottom() - page.height() * v as f32))
            }
            _ => Err(Error::BadParams("`where` is `pos`, `handle`, `at` or `paper`, one of them".into())),
        }
    }

    /// Gives a `tool.input` call's inputs while the active editor is idle: answered at its
    /// last (or one refused), else left for a later frame, refused at its deadline.
    fn go_on_inputting(&mut self, inputting: crate::system::driving::Inputting) {
        use skraft_control::editor::Step;
        let crate::system::driving::Inputting { asker, run, deadline } = inputting;
        if self.docs.active().is_none() {
            asker.answer(Err(skraft_control::Error::Unavailable("no document open".into())));
            return;
        }
        // Its inputs are its client's, whichever frame gives them.
        let client = asker.call.client.clone();
        let step = self.as_client(client.as_deref(), |app| match app.docs.active_mut() {
            Some(d) => run.step(&mut d.editor),
            None => Step::Waiting(run),
        });
        match step {
            Step::Done(outcome) => asker.answer(outcome),
            Step::Waiting(run) if web_time::Instant::now() >= deadline => asker.answer(Err(run.timed_out())),
            Step::Waiting(run) => self.driving.inputting.push(crate::system::driving::Inputting { asker, run, deadline }),
        }
    }

    /// Answers what waited for this frame: real inputs taken in, `tool.input` calls going on,
    /// waits met or out of time, the window's image.
    fn answer_waits(&mut self) {
        use serde_json::json;
        use skraft_control::Answer;
        for inputting in std::mem::take(&mut self.driving.inputting) {
            self.go_on_inputting(inputting);
        }
        let stamp = self.control_stamp();
        for asker in self.driving.taken() {
            asker.answer(Ok(Answer::Json(stamp.clone())));
        }
        // On a sheet, idle waits for its views' lines and pictures too.
        let sheet = self.workspace().stage == crate::workspaces::Stage::Sheet;
        // For the renderer being made, and the 3D view's first picture, too.
        let unready = self.viewport.preparing() || (!sheet && self.viewport.awaiting_picture());
        // And for a box just shown to sit where it is drawn: its handles where a click lands.
        let settled = crate::kit::handles::settled();
        let (revision, idle) = match self.docs.active() {
            Some(d) => (
                d.editor.history().revision(),
                settled
                    && !unready
                    && skraft_control::editor::idle(&d.editor)
                    && !(sheet && (d.lines.busy() || self.viewport.sheet_busy())),
            ),
            None => (0, settled),
        };
        let now = web_time::Instant::now();
        let mut i = 0;
        while i < self.driving.waiting.len() {
            let w = &self.driving.waiting[i];
            let met = w.params.met(revision, idle);
            if met || now >= w.deadline {
                let w = self.driving.waiting.swap_remove(i);
                let mut v = stamp.clone();
                v["timed_out"] = json!(!met);
                w.asker.answer(Ok(Answer::Json(v)));
            } else {
                i += 1;
            }
        }
        if let Some((image, askers)) = self.driving.screenshot_taken() {
            let rgba: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
            let png = crate::system::driving::png(image.width() as u32, image.height() as u32, &rgba);
            for a in askers {
                a.answer(png.clone().map(Answer::Png).map_err(skraft_control::Error::Failed));
            }
        }
    }

    /// The active document's identity and state, as every wait answers it.
    fn control_stamp(&self) -> serde_json::Value {
        use serde_json::json;
        match self.docs.active() {
            Some(d) => skraft_control::editor::stamp(&d.editor, d.id),
            None => json!({ "document": null, "revision": 0, "busy": false, "idle": true }),
        }
    }

    /// `app.save`: the active document to its file or to `p.path`, as « Save as » to a path
    /// chosen (docs/control-protocol.md); answered once written.
    #[cfg(not(target_arch = "wasm32"))]
    fn control_save(&mut self, p: &skraft_control::params::SaveParams) -> skraft_control::Outcome {
        use skraft_control::{Answer, Error};
        let d = self.docs.active().ok_or_else(|| Error::Failed("no document open".into()))?;
        let (id, revision) = (d.id, d.editor.history().revision());
        let path = skraft_control::save_path(p.path.as_deref(), d.path.as_deref().map(std::path::Path::new), p.force)?;
        let path = path.display().to_string();
        self.save_document_to(id, Some(path.clone()));
        // A path given, it is written at once: its outcome taken in now, as the next frame would.
        let mut failed = None;
        for outcome in self.inbox.take() {
            if let file::Outcome::SaveFailed { doc, error } = &outcome
                && *doc == id
            {
                failed = Some(error.clone());
            }
            self.file_outcome(outcome);
        }
        match failed {
            Some(error) => Err(Error::Failed(error)),
            None => Ok(Answer::Json(serde_json::json!({ "path": path, "revision": revision }))),
        }
    }

    /// The browser writes no file: a save is a download, the user's to make.
    #[cfg(target_arch = "wasm32")]
    fn control_save(&mut self, _: &skraft_control::params::SaveParams) -> skraft_control::Outcome {
        Err(skraft_control::Error::Unavailable("app.save: the browser writes no files (a save is a download)".into()))
    }

    /// Answers one call of the control channel (but `app.wait`).
    fn control_call(&mut self, call: &skraft_control::Call, ctx: &egui::Context, frame: &eframe::Frame) -> skraft_control::Outcome {
        // The viewport's own capture is the desktop's (the web's is the window's).
        #[cfg(target_arch = "wasm32")]
        let _ = frame;
        use serde_json::json;
        use skraft_control::params::{DocsAction, DocsParams, NoParams, RunParams};
        use skraft_control::{Answer, Error};
        if !skraft_control::is_method(&call.method) {
            return Err(Error::UnknownMethod(call.method.clone()));
        }
        if let Some(d) = self.docs.active_mut()
            && let Some(mut outcome) = skraft_control::editor::call(&mut d.editor, call)
        {
            // A screenshot's pixels are the viewport's points times this.
            if call.method == "view.camera"
                && let Ok(Answer::Json(v)) = &mut outcome
            {
                v["pixels_per_point"] = json!(ctx.pixels_per_point());
            }
            return outcome;
        }
        let ok = |v: serde_json::Value| Ok(Answer::Json(v));
        match call.method.as_str() {
            "app.ping" => ok(json!({})),
            "app.methods" => ok(skraft_control::methods_json()),
            "app.commands" => {
                call.params::<NoParams>()?;
                // The shortcuts whatever the screen shows of them (hidden under a finger).
                let mac = self.mac();
                let list: Vec<_> = self
                    .command_views()
                    .into_iter()
                    .map(|v| {
                        let shortcut = self.keymap.get(v.id).map(|s| s.display(mac));
                        json!({ "id": v.id, "label": v.label, "enabled": v.enabled, "checked": v.checked, "shortcut": shortcut })
                    })
                    .collect();
                ok(json!(list))
            }
            "app.run" => {
                let p: RunParams = call.params()?;
                self.run(&p.id).map_err(|n| Error::Failed(n.to_string()))?;
                let mut v = self.control_stamp();
                v["status"] =
                    json!(self.docs.active().map(|d| if d.workspace.stage == Stage::Sheet { d.sheet.status() } else { d.editor.status() }));
                ok(v)
            }
            "app.save" => {
                let p: skraft_control::params::SaveParams = call.params()?;
                self.control_save(&p)
            }
            "app.docs" => {
                let p: DocsParams = call.params()?;
                let tab = || p.index.filter(|i| *i < self.docs.len()).ok_or_else(|| Error::Failed(format!("no tab {:?}", p.index)));
                match p.action {
                    DocsAction::List => {}
                    DocsAction::New => self.new_document(),
                    DocsAction::Switch => {
                        let i = tab()?;
                        self.docs.select(i);
                    }
                    DocsAction::Close => {
                        let i = tab()?;
                        if p.force {
                            self.close_now(i);
                        } else {
                            self.tab_action(TabAction::Close(i));
                        }
                    }
                }
                let list: Vec<_> =
                    self.docs.iter().map(|d| json!({ "id": d.id, "name": d.name(), "path": d.path, "modified": d.modified() })).collect();
                let asking = self.closing.as_ref().and_then(|c| c.asking);
                ok(json!({ "docs": list, "shown": self.docs.active_index(), "asking": asking }))
            }
            "app.workspace" => {
                let p: skraft_control::params::WorkspaceParams = call.params()?;
                if let Some(id) = &p.id {
                    self.set_workspace(id).map_err(Error::Failed)?;
                }
                let list: Vec<_> = workspaces::listed()
                    .map(|w| json!({ "id": w.id, "label": (w.label)(), "under_way": w.under_way, "stage": w.stage.id() }))
                    .collect();
                ok(json!({ "workspaces": list, "shown": self.docs.active().map(|d| d.workspace.id) }))
            }
            "app.state" => {
                call.params::<NoParams>()?;
                let naming = self.naming.as_ref().map(|n| {
                    let target = match n.naming.target {
                        skraft_tools::NameTarget::Component(c) => json!({ "component": c.0 }),
                        skraft_tools::NameTarget::Body { part, body } => json!({ "part": part.0, "body": body.0 }),
                    };
                    json!({ "document": n.doc, "target": target, "title": n.naming.title, "name": n.text() })
                });
                // Which app answers: several may run.
                #[cfg(not(target_arch = "wasm32"))]
                let instance = self.registration.as_ref().map(|r| json!(r.info()));
                #[cfg(target_arch = "wasm32")]
                let instance: Option<serde_json::Value> = None;
                let Some(d) = self.docs.active() else {
                    return ok(json!({ "document": null, "toasts": self.toasts.json(), "naming": naming, "instance": instance }));
                };
                let mut state = skraft_control::editor::document_state(&d.editor, d.modified(), &d.path, d.id);
                state["workspace"] = json!(d.workspace.id);
                // On a sheet, the status bar says the sheet's tool's.
                if d.workspace.stage == Stage::Sheet {
                    state["status"] = json!(d.sheet.status());
                }
                state["toasts"] = self.toasts.json();
                state["naming"] = json!(naming);
                state["instance"] = json!(instance);
                ok(state)
            }
            "app.instances" => {
                call.params::<NoParams>()?;
                #[cfg(not(target_arch = "wasm32"))]
                let all = skraft_control::server::default_dir().map(|d| skraft_control::instances::list_json(&d));
                #[cfg(target_arch = "wasm32")]
                let all: Option<serde_json::Value> = None;
                ok(all.unwrap_or_else(|| json!([])))
            }
            #[cfg(not(target_arch = "wasm32"))]
            "app.screenshot" => {
                // Without a size (`serve` takes the others).
                call.params::<skraft_control::params::ScreenshotParams>()?;
                let shot = frame.wgpu_render_state().and_then(|s| self.viewport.capture(s));
                match shot.map(|(w, h, px)| crate::system::driving::png(w, h, &px)) {
                    Some(Ok(png)) => Ok(Answer::Png(png)),
                    Some(Err(e)) => Err(Error::Failed(e)),
                    None => Err(Error::Unavailable("nothing drawn yet".into())),
                }
            }
            "ui.handles" => {
                let p: skraft_control::params::UiHandlesParams = call.params()?;
                let list: Vec<_> = crate::kit::handles::last(&p.prefix)
                    .into_iter()
                    .map(|h| {
                        json!({
                            "name": h.name,
                            "enabled": h.enabled,
                            "min": [h.rect.min.x, h.rect.min.y],
                            "max": [h.rect.max.x, h.rect.max.y],
                            "center": [h.rect.center().x, h.rect.center().y],
                        })
                    })
                    .collect();
                ok(json!({ "handles": list, "pixels_per_point": ctx.pixels_per_point() }))
            }
            "ui.messages" => {
                let p: skraft_control::params::UiMessagesParams = call.params()?;
                let list: Vec<_> = self.driving.messages.iter().map(|m| json!({ "text": m.text, "ms": m.ms })).collect();
                if p.clear {
                    self.driving.messages.clear();
                }
                ok(json!({ "messages": list }))
            }
            m if skraft_control::editor::is_editors(m) => Err(Error::Failed("no document open".into())),
            m => Err(Error::UnknownMethod(m.into())),
        }
    }
}

impl SkraftApp {
    /// The title bar's mark of the control channel (desktop; faint while off); frames follow
    /// while it flashes.
    pub(super) fn remote_mark(&mut self, ctx: &egui::Context) -> Option<titlebar::RemoteMark> {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = ctx;
            None
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            use crate::system::control::Status;
            let status = self.remote.status();
            if let Some(r) = &mut self.registration
                && let Err(e) = r.set_port(match &status {
                    Status::On { port, .. } => Some(*port),
                    _ => None,
                })
            {
                log::warn!("the registry of running apps: {e}");
            }
            match status {
                Status::Off => Some(titlebar::RemoteMark {
                    on: false,
                    port: self.prefs.remote_port,
                    served: 0,
                    flash: 0.0,
                    error: None,
                    token_file: None,
                    console: None,
                }),
                Status::On { port, served, flash, token_file, console } => {
                    if flash > 0.0 {
                        ctx.request_repaint();
                    }
                    Some(titlebar::RemoteMark { on: true, port, served, flash, error: None, token_file, console: Some(console) })
                }
                Status::Failed { port, error } => Some(titlebar::RemoteMark {
                    on: true,
                    port,
                    served: 0,
                    flash: 0.0,
                    error: Some(error),
                    token_file: None,
                    console: None,
                }),
            }
        }
    }
}

/// `ui.drop`'s files, absolute and there (desktop), its frames hovering, whether dropped.
fn ui_drop_paths(call: &skraft_control::Call) -> Result<(Vec<std::path::PathBuf>, usize, bool), skraft_control::Error> {
    use skraft_control::Error;
    let p = call.params::<skraft_control::params::UiDropParams>()?;
    if cfg!(target_arch = "wasm32") {
        return Err(Error::Unavailable("ui.drop: the browser gives no files from a path".into()));
    }
    let paths = p
        .paths
        .iter()
        .map(|path| {
            let path = std::path::PathBuf::from(path);
            if !path.is_absolute() {
                return Err(Error::BadParams(format!("ui.drop: {} is not an absolute path", path.display())));
            }
            if !path.is_file() {
                return Err(Error::Failed(format!("ui.drop: no file {}", path.display())));
            }
            Ok(path)
        })
        .collect::<Result<Vec<_>, Error>>()?;
    Ok((paths, p.hover.unwrap_or(4).min(100) as usize, p.drop.unwrap_or(true)))
}
