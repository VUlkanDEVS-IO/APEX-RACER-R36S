use darkz_apex_input::{mapping::ControlMap, SCREEN_HEIGHT, SCREEN_WIDTH};

fn main() {
    let map = ControlMap::r36s_go_super();
    println!("DARKZ Apex Input Rust 0.1.0");
    println!("target: R36S / ArkOS / {}x{}", SCREEN_WIDTH, SCREEN_HEIGHT);
    println!("right stick ABS axes: {:?}", map.right_stick_axes());

    if std::env::args().any(|arg| arg == "--probe") {
        #[cfg(target_os = "linux")]
        match darkz_apex_input::evdev::EvdevReader::find_go_super() {
            Ok(device) => {
                let (vendor, product) = device.vendor_product();
                println!("controller: {} ({:04x}:{:04x}) at {}", device.name(), vendor, product, device.path().display());
            }
            Err(error) => {
                eprintln!("controller probe failed: {}", error);
                std::process::exit(2);
            }
        }
        #[cfg(not(target_os = "linux"))]
        eprintln!("--probe is only available on Linux");
    } else {
        println!("Use --probe on the R36S to identify the physical GO-Super event node.");
    }
}
