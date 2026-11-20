use crate::{menu::Menu, renderer::Renderer};
use crate::{menu::Menu, renderer::Renderer};
use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

struct EngineApp {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    menu: Menu,
}
impl ApplicationHandler for EngineApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        event_loop.set_control_flow(ControlFlow::Wait);
        let attrs = Window::default_attributes()
            .with_title("mc-engine — Minecraft title menu")
            .with_inner_size(winit::dpi::LogicalSize::new(960.0, 540.0));
        match event_loop.create_window(attrs) {
            Ok(w) => {
                let w = Arc::new(w);
                match Renderer::new(w.clone()) {
                    Ok(r) => {
                        println!("client: title menu booted");
                        self.renderer = Some(r);
                        self.window = Some(w.clone());
                        w.request_redraw();
                    }
                    Err(e) => {
                        eprintln!("renderer init: {e}");
                        event_loop.exit();
                    }
                }
            }
            Err(e) => {
                eprintln!("window init: {e}");
                event_loop.exit();
            }
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(r) = &mut self.renderer {
                    r.resize(size.width, size.height);
                }
                window.request_redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.menu.cursor_moved(position.x, position.y);
                window.request_redraw();
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let size = window.inner_size();
                if self.menu.activate_hovered(size.width, size.height) {
                    event_loop.exit();
                } else {
                    window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Escape) => {
                        self.menu.back();
                        window.request_redraw();
                    }
                    PhysicalKey::Code(KeyCode::ArrowDown) => {
                        let size = window.inner_size();
                        self.menu.move_focus(1, size.width, size.height);
                        window.request_redraw();
                    }
                    PhysicalKey::Code(KeyCode::ArrowUp) => {
                        let size = window.inner_size();
                        self.menu.move_focus(-1, size.width, size.height);
                        window.request_redraw();
                    }
                    PhysicalKey::Code(KeyCode::Enter) | PhysicalKey::Code(KeyCode::NumpadEnter) => {
                        let size = window.inner_size();
                        if self.menu.activate_focus(size.width, size.height) {
                            event_loop.exit();
                        } else {
                            window.request_redraw();
                        }
                    }
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(r) = &mut self.renderer {
                    let size = window.inner_size();
                    let pixels = self.menu.draw(size.width, size.height);
                    if let Err(e) = r.render(&pixels) {
                        eprintln!("frame render: {e}");
                        event_loop.exit();
                    }
                }
            }
            _ => {}
        }
    }
}
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = EngineApp {
        window: None,
        renderer: None,
        menu: Menu::new(),
    };
    event_loop.run_app(&mut app)?;
    Ok(())
}
