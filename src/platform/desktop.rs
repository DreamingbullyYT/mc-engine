use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

struct EngineApp {
    window: Option<Window>,
}

impl ApplicationHandler for EngineApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title("mc-engine — Vulkan prototype")
            .with_inner_size(winit::dpi::LogicalSize::new(960.0, 540.0));

        match event_loop.create_window(attributes) {
            Ok(window) => {
                println!("platform: window created; renderer initialization pending");
                self.window = Some(window);
            }
            Err(error) => {
                eprintln!("platform: window creation failed: {error}");
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let WindowEvent::CloseRequested = event {
            event_loop.exit();
        }
    }
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = EngineApp { window: None };
    event_loop.run_app(&mut app)?;
    Ok(())
}
