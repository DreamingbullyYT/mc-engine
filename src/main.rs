mod platform;
mod renderer;

fn main() {
    if let Err(error) = renderer::initialize() {
        eprintln!("renderer initialization failed: {error}");
        std::process::exit(1);
    }

    #[cfg(not(target_os = "android"))]
    if let Err(error) = platform::run() {
        eprintln!("mc-engine startup failed: {error}");
        std::process::exit(1);
    }

    #[cfg(target_os = "android")]
    println!("mc-engine: Android entry integration is the next platform milestone");
}

#[cfg(test)]
mod tests {
    #[test]
    fn bootstrap_test_runs() {
        assert_eq!(2 + 2, 4);
    }
}
