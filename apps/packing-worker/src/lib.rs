//! The cutting solvers' web worker (docs/model/packing.md#in-skraft): `web/packing-worker.js`
//! loads this module and hands it each diagram the UI posts; the solution goes back the same
//! way. Only the solvers are here: no document, no kernel.
//!
//! The protocol, which the UI's `workspaces/parts/diagram.rs` follows: a problem's name
//! ([`Named::NAME`]) and its `Instance` in MessagePack in; a `Result<Solution, String>` in
//! MessagePack out, the error the solver's, as text.
//!
//! A panic cannot be caught in wasm (`panic = abort`): the hook writes it to the console, the
//! call traps, and the UI drops this worker, the diagram failed.

use serde::Serialize;
use serde::de::DeserializeOwned;
use skraft_packing::linear::Linear;
use skraft_packing::sheet::guillotine::Guillotine;
use skraft_packing::sheet::rectangle::Rectangle;
use skraft_packing::{Instance, Problem, Solution};

/// A problem the worker solves, by its name in the protocol.
pub trait Named: Problem {
    const NAME: &'static str;
}

impl Named for Guillotine {
    const NAME: &'static str = "guillotine";
}

impl Named for Rectangle {
    const NAME: &'static str = "rectangle";
}

impl Named for Linear {
    const NAME: &'static str = "linear";
}

/// Solves the instance of problem `name` in `bytes`: the answer's bytes, or why the message
/// does not read.
pub fn run(name: &str, bytes: &[u8]) -> Result<Vec<u8>, String> {
    match name {
        Guillotine::NAME => solve::<Guillotine>(bytes),
        Rectangle::NAME => solve::<Rectangle>(bytes),
        Linear::NAME => solve::<Linear>(bytes),
        _ => Err(format!("unknown problem: {name}")),
    }
}

fn solve<P: Problem>(bytes: &[u8]) -> Result<Vec<u8>, String>
where
    Instance<P>: DeserializeOwned,
    Solution<P>: Serialize,
{
    let instance: Instance<P> = rmp_serde::from_slice(bytes).map_err(|e| format!("instance: {e}"))?;
    let answer = skraft_packing::solve(&instance).map_err(|e| format!("{e:?}"));
    rmp_serde::to_vec(&answer).map_err(|e| format!("solution: {e}"))
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(start)]
    pub fn start() {
        std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
    }

    /// [`super::run`], for the worker's script.
    #[wasm_bindgen]
    pub fn run(name: &str, bytes: &[u8]) -> Result<Vec<u8>, JsError> {
        super::run(name, bytes).map_err(|e| JsError::new(&e))
    }
}

#[cfg(test)]
mod tests {
    use skraft_packing::linear::{LinearItem, LinearStock};

    use super::*;

    #[test]
    fn solves_what_it_is_sent() {
        let instance = Instance {
            stock: vec![LinearStock::format(2400)],
            spacing: 4,
            margin: 0,
            keep: None,
            items: vec![LinearItem { length: 700, copies: 4 }],
            rules: Linear,
        };
        let bytes = run(Linear::NAME, &rmp_serde::to_vec(&instance).unwrap()).unwrap();
        let answer: Result<Solution<Linear>, String> = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!(answer.unwrap(), skraft_packing::solve(&instance).unwrap());
    }

    #[test]
    fn tells_what_it_cannot_solve() {
        let instance = Instance {
            stock: vec![LinearStock::format(500)],
            spacing: 4,
            margin: 0,
            keep: None,
            items: vec![LinearItem { length: 700, copies: 1 }],
            rules: Linear,
        };
        let bytes = run(Linear::NAME, &rmp_serde::to_vec(&instance).unwrap()).unwrap();
        let answer: Result<Solution<Linear>, String> = rmp_serde::from_slice(&bytes).unwrap();
        assert!(answer.is_err());
        assert!(run("nothing", &[]).is_err());
    }
}
