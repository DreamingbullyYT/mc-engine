use wgpu::{Backends, Instance, InstanceDescriptor, PowerPreference, RequestAdapterOptions};

pub fn initialize() -> Result<(), Box<dyn std::error::Error>> {
    pollster::block_on(initialize_async())
}

async fn initialize_async() -> Result<(), Box<dyn std::error::Error>> {
    let instance = Instance::new(InstanceDescriptor {
        backends: Backends::VULKAN,
        ..Default::default()
    });

    let adapter = instance
        .request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
        })
        .await?;

    let info = adapter.get_info();
    let limits = adapter.limits();

    println!("renderer: Vulkan adapter found");
    println!("renderer: name={}", info.name);
    println!("renderer: vendor={}", info.vendor);
    println!("renderer: device={:?}", info.device_type);
    println!("renderer: backend={:?}", info.backend);
    println!(
        "renderer: max_texture_dimension_2d={}",
        limits.max_texture_dimension_2d
    );

    let (_device, _queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("mc-engine prototype device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            ..Default::default()
        })
        .await?;

    println!("renderer: logical device created successfully");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn vulkan_backend_is_the_only_enabled_backend() {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            ..Default::default()
        });
        assert_eq!(instance.enabled_backend_features(), wgpu::Backends::VULKAN);
    }
}
