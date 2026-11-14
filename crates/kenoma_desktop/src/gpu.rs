//! Opening a GPU device without a window, for screenshots and tests.

/// Why no device could be opened.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum GpuError {
    #[error(
        "no suitable GPU adapter was found ({0}). Kenoma needs a Vulkan or OpenGL ES 3 \
         capable graphics driver"
    )]
    NoAdapter(String),
    #[error("the GPU adapter `{adapter}` could not provide a device: {reason}")]
    Device { adapter: String, reason: String },
}

/// A device and queue that are not tied to any window surface.
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter: wgpu::AdapterInfo,
}

impl Gpu {
    /// Picks the most capable adapter (honouring the `WGPU_BACKEND` and
    /// `WGPU_POWER_PREF` environment variables) and opens a device on it.
    pub fn headless() -> Result<Self, GpuError> {
        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.backends =
            wgpu::Backends::from_env().unwrap_or(wgpu::Backends::PRIMARY | wgpu::Backends::GL);
        descriptor.flags = wgpu::InstanceFlags::from_build_config().with_env();
        let instance = wgpu::Instance::new(descriptor);

        let wanted = wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::from_env()
                .unwrap_or(wgpu::PowerPreference::HighPerformance),
            force_fallback_adapter: false,
            compatible_surface: None,
        };
        let adapter = pollster::block_on(instance.request_adapter(&wanted))
            .map_err(|error| GpuError::NoAdapter(error.to_string()))?;
        let info = adapter.get_info();

        // The OpenGL backend cannot promise the full default limits.
        let required_limits = if info.backend == wgpu::Backend::Gl {
            wgpu::Limits::downlevel_webgl2_defaults()
        } else {
            wgpu::Limits::default()
        };
        let descriptor = wgpu::DeviceDescriptor {
            label: Some("kenoma headless"),
            required_limits,
            ..wgpu::DeviceDescriptor::default()
        };
        let (device, queue) =
            pollster::block_on(adapter.request_device(&descriptor)).map_err(|error| {
                GpuError::Device {
                    adapter: info.name.clone(),
                    reason: error.to_string(),
                }
            })?;

        Ok(Self {
            device,
            queue,
            adapter: info,
        })
    }

    /// The adapter's name and backend, for messages: `NVIDIA RTX … (Vulkan)`.
    pub fn describe(&self) -> String {
        describe_adapter(&self.adapter)
    }
}

/// An adapter's name and backend, for messages.
pub fn describe_adapter(info: &wgpu::AdapterInfo) -> String {
    format!("{} ({:?})", info.name, info.backend)
}
