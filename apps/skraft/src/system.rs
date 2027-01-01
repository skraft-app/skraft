//! What the app needs from its platform and process: files and their dialogs, the web page
//! and its workers, crashes, the build's identity, the documents the system opens, the
//! language and separators, dates, images and cutting diagrams off the interface's thread, thumbnails, the
//! clipboard, printing, the files and links it hands to the system, the control channel and its
//! driving.

pub(crate) mod autosave;
#[cfg(target_os = "macos")]
pub(crate) mod awake;
pub(crate) mod clipboard;
pub(crate) mod community;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod control;
#[cfg(not(target_arch = "wasm32"))]
pub mod crash;
pub(crate) mod dates;
pub(crate) mod driving;
pub(crate) mod file;
#[cfg(windows)]
pub(crate) mod focus;
#[cfg(not(target_arch = "wasm32"))]
mod frames;
pub(crate) mod gpu;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod gpu_errors;
pub(crate) mod http;
pub(crate) mod identity;
pub(crate) mod images;
pub(crate) mod language;
pub(crate) mod open;
#[cfg(not(target_arch = "wasm32"))]
pub mod opened;
#[cfg(target_arch = "wasm32")]
pub(crate) mod packing;
pub(crate) mod print;
pub(crate) mod report;
pub(crate) mod separators;
pub(crate) mod thumbnails;
#[cfg(target_arch = "wasm32")]
pub(crate) mod web;
#[cfg(target_arch = "wasm32")]
pub(crate) mod web_crash;
#[cfg(target_arch = "wasm32")]
pub(crate) mod web_worker;
#[cfg(target_arch = "wasm32")]
pub(crate) mod worker;
