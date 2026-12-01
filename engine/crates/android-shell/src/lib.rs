#![cfg(target_os = "android")]

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    platform::android::{activity::AndroidApp, EventLoopBuilderExtAndroid},
    window::{Window, WindowId},
};

#[derive(Default)]
struct Shell {
    window: Option<Window>,
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            self.window = event_loop
                .create_window(Window::default_attributes().with_title("Weft Engine"))
                .ok();
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        // Drop the window while Android has withdrawn its native surface.
        self.window = None;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if matches!(event, WindowEvent::CloseRequested) {
            event_loop.exit();
        }
    }
}

#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    let mut builder = EventLoop::builder();
    builder.with_android_app(app);

    let Ok(event_loop) = builder.build() else {
        return;
    };

    let mut shell = Shell::default();
    let _ = event_loop.run_app(&mut shell);
}
