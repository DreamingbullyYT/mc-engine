fn main() {
    #[cfg(not(target_os = "android"))]
    if let Err(error) = mc_engine::platform::run() {
        eprintln!("mc-engine startup failed: {error}");
        std::process::exit(1);
    }
}
