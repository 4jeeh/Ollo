//! Shared desktop GPU renderer (`vello` + `wgpu` + `vello_cpu` fallback) and AccessKit builder.

pub mod a11y;
pub mod scene;
pub mod surface;

pub use a11y::build_accesskit_tree;
pub use scene::{RenderError, build_gpu_scene, render_offscreen_png};
pub use surface::{
    SurfaceError, build_surface_config, pick_transparent_alpha_mode,
    transparent_instance_descriptor,
};
