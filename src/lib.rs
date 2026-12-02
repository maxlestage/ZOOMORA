//! ZOOMORA, the presentation website: the texts, routes, art and islands shared by the
//! server and the browser, the server (native) and the browser bundle (wasm32).

pub mod art;
pub mod content;
pub mod game;
pub mod i18n;
pub mod islands;
pub mod routes;
pub mod scenes;

#[cfg(not(target_arch = "wasm32"))]
pub mod server;

#[cfg(target_arch = "wasm32")]
mod client;
