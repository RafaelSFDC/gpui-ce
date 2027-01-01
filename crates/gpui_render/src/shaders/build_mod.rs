//! Build-script view of the Rust-authored shader modules without `gpui` host ABI bindings.

#![allow(dead_code, unused_assignments, unused_imports)]

pub mod common;
#[path = "interface_core.rs"]
pub mod interface;

mod corner_smoothing;
mod emoji;
mod filters;
mod linkage;
mod paths;
mod quads;
mod shadows;
mod sprites;

pub use emoji::emoji_rasterization;
pub use filters::{blur, surface};
pub use linkage::base;
pub use paths::{path, path_rasterization};
pub use quads::quad;
pub use shadows::shadow;
pub use sprites::{monochrome_sprite, polychrome_sprite, subpixel_sprite, underline};
