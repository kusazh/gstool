#![warn(clippy::pedantic)]

mod app;

mod core;
mod io;
mod logic;
mod ui;
mod util;

#[cfg(target_arch = "wasm32")]
pub mod web;

pub use app::App;
