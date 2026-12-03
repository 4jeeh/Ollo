use thiserror::Error;
use wgpu::{
    Backends, CompositeAlphaMode, Dx12BackendOptions, Dx12SwapchainKind, InstanceDescriptor,
    InstanceFlags, SurfaceCapabilities, SurfaceColorSpace, SurfaceConfiguration, TextureFormat,
    TextureUsages,
};

#[derive(Debug, Error)]
pub enum SurfaceError {
    #[error("surface supports no texture formats")]
    NoSupportedFormats,
    #[error("surface width/height must be non-zero")]
    ZeroExtent,
}

/// Platform-aware `wgpu::InstanceDescriptor` enabling DirectComposition visual transparency on DX12.
#[must_use]
pub fn transparent_instance_descriptor() -> InstanceDescriptor {
    let mut desc = InstanceDescriptor {
        backends: Backends::PRIMARY,
        flags: InstanceFlags::default(),
        ..InstanceDescriptor::new_without_display_handle()
    };
    // Crucial on Windows DX12: `DxgiFromHwnd` produces an opaque black surface.
    // `DxgiFromVisual` creates a DirectComposition visual supporting per-pixel alpha.
    desc.backend_options.dx12 = Dx12BackendOptions {
        presentation_system: Dx12SwapchainKind::DxgiFromVisual,
        ..Dx12BackendOptions::default()
    };
    desc
}

/// Selects the safest transparent `CompositeAlphaMode` supported by the active compositor.
#[must_use]
pub fn pick_transparent_alpha_mode(caps: &SurfaceCapabilities) -> CompositeAlphaMode {
    let preferred = [
        CompositeAlphaMode::PreMultiplied,
        CompositeAlphaMode::PostMultiplied,
        CompositeAlphaMode::Inherit,
        CompositeAlphaMode::Auto,
        CompositeAlphaMode::Opaque,
    ];
    for mode in preferred {
        if caps.alpha_modes.contains(&mode) {
            return mode;
        }
    }
    CompositeAlphaMode::Auto
}

/// Builds a `SurfaceConfiguration` validated against actual device capabilities.
pub fn build_surface_config(
    caps: &SurfaceCapabilities,
    width: u32,
    height: u32,
) -> Result<SurfaceConfiguration, SurfaceError> {
    if width == 0 || height == 0 {
        return Err(SurfaceError::ZeroExtent);
    }
    let format = caps
        .formats
        .iter()
        .copied()
        .find(|f| matches!(f, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm))
        .or_else(|| caps.formats.first().copied())
        .ok_or(SurfaceError::NoSupportedFormats)?;

    Ok(SurfaceConfiguration {
        usage: TextureUsages::RENDER_ATTACHMENT,
        format,
        width,
        height,
        present_mode: wgpu::PresentMode::AutoVsync,
        desired_maximum_frame_latency: 2,
        alpha_mode: pick_transparent_alpha_mode(caps),
        view_formats: vec![],
        color_space: SurfaceColorSpace::Srgb,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_premultiplied_when_available() {
        let caps = SurfaceCapabilities {
            formats: vec![TextureFormat::Bgra8Unorm],
            format_capabilities: Vec::new(),
            present_modes: vec![wgpu::PresentMode::Fifo],
            alpha_modes: vec![
                CompositeAlphaMode::Opaque,
                CompositeAlphaMode::PreMultiplied,
            ],
            usages: TextureUsages::RENDER_ATTACHMENT,
        };
        let cfg = build_surface_config(&caps, 300, 80).expect("surface config");
        assert_eq!(cfg.alpha_mode, CompositeAlphaMode::PreMultiplied);
        assert_eq!(cfg.format, TextureFormat::Bgra8Unorm);
    }
}
