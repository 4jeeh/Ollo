use std::future::Future;
use std::pin::pin;
use std::sync::{Arc, mpsc};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

use ollo_core::generated_tokens::colors;
use ollo_core::{I18nCatalog, RenderSnapshot};
use ollo_renderer::{build_gpu_scene, build_surface_config, transparent_instance_descriptor};
use vello::kurbo::Affine;
use vello::peniko::Color;
use vello::{AaConfig, AaSupport, RenderParams, Renderer, RendererOptions, Scene};
use wgpu::util::{TextureBlitter, TextureBlitterBuilder};
use wgpu::{CompositeAlphaMode, CurrentSurfaceTexture, TextureFormat, TextureUsages};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice2, IDCompositionDesktopDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::core::{IUnknown, Interface};

use super::{Result, win32};
use crate::WinPlatformError;

fn gpu_error(operation: &str, error: impl std::fmt::Display) -> WinPlatformError {
    WinPlatformError::Gpu(format!("{operation}: {error}"))
}

pub(super) fn instance() -> wgpu::Instance {
    let mut descriptor = transparent_instance_descriptor();
    descriptor.backends = wgpu::Backends::DX12;
    wgpu::Instance::new(descriptor)
}

struct ThreadWake(Thread);

impl Wake for ThreadWake {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWake(thread::current())));
    let mut context = Context::from_waker(&waker);

    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(),
        }
    }
}

pub(super) struct Gpu {
    pub instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
    errors: mpsc::Receiver<wgpu::Error>,
}

impl Gpu {
    pub fn new(instance: wgpu::Instance, composition: &CompositionSurface) -> Result<Self> {
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&composition.surface),
            ..Default::default()
        }))
        .map_err(|err| WinPlatformError::NoDx12Adapter(err.to_string()))?;
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("Ollo DX12"),
            required_features: adapter.features() & wgpu::Features::CLEAR_TEXTURE,
            ..Default::default()
        }))
        .map_err(|err| gpu_error("request_device", err))?;
        let (send_error, errors) = mpsc::channel();
        device.on_uncaptured_error(Arc::new(move |error| {
            let _ = send_error.send(error);
        }));
        let renderer = Renderer::new(
            &device,
            RendererOptions {
                antialiasing_support: AaSupport::area_only(),
                ..Default::default()
            },
        )
        .map_err(|err| gpu_error("create Vello renderer", err))?;
        let gpu = Self {
            instance,
            adapter,
            device,
            queue,
            renderer,
            errors,
        };
        gpu.check_error("create Vello renderer")?;
        Ok(gpu)
    }

    fn check_error(&self, operation: &str) -> Result<()> {
        match self.errors.try_recv() {
            Ok(error) => Err(gpu_error(operation, error)),
            Err(_) => Ok(()),
        }
    }
}

struct FrameTarget {
    width: u32,
    height: u32,
    format: TextureFormat,
    alpha: CompositeAlphaMode,
    intermediate: wgpu::TextureView,
    blitter: TextureBlitter,
}

pub(super) struct CompositionSurface {
    surface: wgpu::Surface<'static>,
    frame: Option<FrameTarget>,
    target: IDCompositionTarget,
    visual: IDCompositionVisual,
    desktop: IDCompositionDesktopDevice,
    needs_configure: bool,
}

impl CompositionSurface {
    pub fn new(instance: &wgpu::Instance, hwnd: HWND) -> Result<Self> {
        let desktop: IDCompositionDesktopDevice =
            unsafe { DCompositionCreateDevice2(None::<&IUnknown>) }
                .map_err(|err| win32("DCompositionCreateDevice2", err))?;
        let target = unsafe { desktop.CreateTargetForHwnd(hwnd, true) }
            .map_err(|err| win32("CreateTargetForHwnd", err))?;
        let visual = unsafe { desktop.CreateVisual() }.map_err(|err| win32("CreateVisual", err))?;
        let visual: IDCompositionVisual = visual.into();
        unsafe { target.SetRoot(&visual) }.map_err(|err| win32("SetRoot", err))?;
        let surface = Self::bind_visual(instance, &visual)?;
        Ok(Self {
            surface,
            frame: None,
            target,
            visual,
            desktop,
            needs_configure: true,
        })
    }

    pub fn extent(&self) -> Option<(u32, u32)> {
        self.frame.as_ref().map(|frame| (frame.width, frame.height))
    }

    fn bind_visual(
        instance: &wgpu::Instance,
        visual: &IDCompositionVisual,
    ) -> Result<wgpu::Surface<'static>> {
        // SAFETY: visual is a live IDCompositionVisual and wgpu retains its own COM reference.
        unsafe {
            instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::CompositionVisual(
                visual.as_raw(),
            ))
        }
        .map_err(|err| gpu_error("create DirectComposition surface", err))
    }

    fn configure(&mut self, gpu: &Gpu, width: u32, height: u32) -> Result<()> {
        let limit = gpu.device.limits().max_texture_dimension_2d;
        if width > limit || height > limit {
            return Err(gpu_error(
                "configure surface",
                format!("{width}x{height} exceeds GPU texture limit {limit}"),
            ));
        }
        let caps = self.surface.get_capabilities(&gpu.adapter);
        let mut config = build_surface_config(&caps, width, height)
            .map_err(|err| gpu_error("choose composition surface config", err))?;
        if !caps
            .color_spaces(config.format)
            .contains(wgpu::SurfaceColorSpaces::SRGB)
        {
            config.color_space = wgpu::SurfaceColorSpace::Auto;
        }
        self.surface.configure(&gpu.device, &config);
        gpu.check_error("configure DirectComposition swapchain")?;
        unsafe { self.desktop.Commit() }
            .map_err(|err| win32("Commit DirectComposition swapchain", err))?;

        if let Some(frame) = self.frame.as_mut() {
            if (frame.width, frame.height) != (width, height) {
                frame.intermediate = create_intermediate(&gpu.device, width, height);
                frame.width = width;
                frame.height = height;
            }
            if frame.format != config.format || frame.alpha != config.alpha_mode {
                frame.blitter = create_blitter(&gpu.device, config.format, config.alpha_mode);
                frame.format = config.format;
                frame.alpha = config.alpha_mode;
            }
        } else {
            self.frame = Some(FrameTarget {
                width,
                height,
                format: config.format,
                alpha: config.alpha_mode,
                intermediate: create_intermediate(&gpu.device, width, height),
                blitter: create_blitter(&gpu.device, config.format, config.alpha_mode),
            });
        }
        self.needs_configure = false;
        gpu.check_error("create composition rendering resources")
    }

    pub fn render(
        &mut self,
        gpu: &mut Gpu,
        snapshot: &RenderSnapshot,
        i18n: &I18nCatalog,
        (width, height): (u32, u32),
        scale: f64,
        settings: bool,
    ) -> Result<bool> {
        if width == 0 || height == 0 {
            return Ok(false);
        }
        if self.needs_configure || self.extent() != Some((width, height)) {
            self.configure(gpu, width, height)?;
        }
        let mut acquired = self.surface.get_current_texture();
        if matches!(
            acquired,
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost
        ) {
            if matches!(acquired, CurrentSurfaceTexture::Lost) {
                self.surface = Self::bind_visual(&gpu.instance, &self.visual)?;
            }
            self.configure(gpu, width, height)?;
            acquired = self.surface.get_current_texture();
        }
        let texture = match acquired {
            CurrentSurfaceTexture::Success(texture) => texture,
            CurrentSurfaceTexture::Suboptimal(texture) => {
                self.needs_configure = true;
                texture
            }
            CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => return Ok(false),
            error => {
                gpu.check_error("acquire composition frame")?;
                return Err(gpu_error("acquire composition frame", format!("{error:?}")));
            }
        };
        let Some(frame) = &self.frame else {
            return Err(gpu_error("render", "missing intermediate texture"));
        };
        let build = if settings {
            ollo_renderer::build_settings_scene
        } else {
            build_gpu_scene
        };
        let logical_scene = build(
            snapshot,
            i18n,
            f64::from(width) / scale,
            f64::from(height) / scale,
        );
        let mut scene = Scene::new();
        scene.append(&logical_scene, Some(Affine::scale(scale)));
        let base_color = if settings {
            let token = colors::BG_ELEVATED;
            Color::from_rgb8(token.r, token.g, token.b)
        } else {
            Color::TRANSPARENT
        };
        gpu.renderer
            .render_to_texture(
                &gpu.device,
                &gpu.queue,
                &scene,
                &frame.intermediate,
                &RenderParams {
                    base_color,
                    width,
                    height,
                    antialiasing_method: AaConfig::Area,
                },
            )
            .map_err(|err| gpu_error("render Vello frame", err))?;
        let view = texture.texture.create_view(&Default::default());
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Ollo composition blit"),
            });
        frame
            .blitter
            .copy(&gpu.device, &mut encoder, &frame.intermediate, &view);
        gpu.queue.submit([encoder.finish()]);
        gpu.queue.present(texture);
        gpu.check_error("present composition frame")?;
        Ok(true)
    }
}

impl Drop for CompositionSurface {
    fn drop(&mut self) {
        unsafe {
            let _ = self.visual.SetContent(None::<&IUnknown>);
            let _ = self.target.SetRoot(None::<&IDCompositionVisual>);
            let _ = self.desktop.Commit();
        }
    }
}

fn create_blitter(
    device: &wgpu::Device,
    format: TextureFormat,
    alpha: CompositeAlphaMode,
) -> TextureBlitter {
    let builder = TextureBlitterBuilder::new(device, format);
    if alpha == CompositeAlphaMode::PreMultiplied {
        // Vello stores straight alpha. DXGI expects RGB multiplied by alpha in these buffers.
        builder
            .blend_state(wgpu::BlendState {
                color: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::SrcAlpha,
                    dst_factor: wgpu::BlendFactor::Zero,
                    operation: wgpu::BlendOperation::Add,
                },
                alpha: wgpu::BlendComponent::REPLACE,
            })
            .build()
    } else {
        builder.build()
    }
}

fn create_intermediate(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("Ollo Vello intermediate"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}
