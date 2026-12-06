//! Shared desktop GPU renderer (`vello` + `wgpu` + `vello_cpu` fallback) and AccessKit builder.

pub mod a11y;
mod canvas;
mod expanded;
mod icons;
pub mod layout;
pub mod scene;
pub mod surface;
mod text;

pub use a11y::build_accesskit_tree;
pub use layout::{ALL_TABS, LogicalRect, ShellHitAction, ShellLayoutRegions, tab_label_key};
pub use scene::{RenderError, build_gpu_scene, render_offscreen_png};
pub use surface::{
    SurfaceError, build_surface_config, pick_transparent_alpha_mode,
    transparent_instance_descriptor,
};
