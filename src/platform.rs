mod app;

#[cfg(not(target_os = "android"))]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    app::run(winit::event_loop::EventLoop::new()?)
}

/// NativeActivity entry point (called by Android with the activity's `AndroidApp`).
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    let result = winit::event_loop::EventLoop::builder()
        .with_android_app(android)
        .build()
        .map_err(Into::into)
        .and_then(app::run);
    if let Err(error) = result {
        eprintln!("mc-engine startup failed: {error}");
    }
}
