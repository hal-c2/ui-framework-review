slint::include_modules!();
pub mod app;
pub mod html;
pub mod store;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(not(target_arch = "wasm32"))]
pub mod native;
