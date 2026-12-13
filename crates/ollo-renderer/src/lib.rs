//! Shared desktop GPU renderer (`vello` + `wgpu` + `vello_cpu` fallback) and AccessKit builder.

pub mod a11y;
mod canvas;
mod expanded;
mod expanded_tabs;
mod icons;
pub mod layout;
mod mascot;
pub mod scene;
pub mod settings_ui;
pub mod surface;
mod text;

pub use a11y::build_accesskit_tree;
pub use layout::{
    ALL_TABS, AssistantChipKind, LogicalRect, ShelfRowRegions, ShellHitAction, ShellLayoutRegions,
    tab_label_key,
};
pub use scene::{RenderError, build_gpu_scene, render_offscreen_png};
pub use settings_ui::{
    SETTINGS_FEATURES, SettingsHitAction, SettingsLayoutRegions, build_settings_accesskit_tree,
    build_settings_scene, feature_label_key, placement_label_key, render_settings_offscreen_png,
};
pub use surface::{
    SurfaceError, build_surface_config, pick_transparent_alpha_mode,
    transparent_instance_descriptor,
};
