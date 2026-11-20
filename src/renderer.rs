use wgpu::{Backends, Instance, InstanceDescriptor, PowerPreference, RequestAdapterOptions};

pub fn initialize() -> Result<(), Box<dyn std::error::Error>> {
    pollster::block_on(initialize_async())
}

async fn initialize_async() -> Result<(), Box<dyn std::error::Error>> {
    let mut instance_descriptor = InstanceDescriptor::new_without_display_handle();
    instance_descriptor.backends = Backends::VULKAN;
    let instance = Instance::new(instance_descriptor);

    let adapter = instance
        .request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
            apply_limit_buckets: false,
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
        assert_eq!(
            wgpu::Instance::enabled_backend_features(),
            wgpu::Backends::VULKAN
        );

        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.backends = wgpu::Backends::VULKAN;
        let _instance = wgpu::Instance::new(descriptor);
    }
}
