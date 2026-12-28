use darkz_apex_input::{mapping::ControlMap, SCREEN_HEIGHT, SCREEN_WIDTH};
fn main() {
    let map = ControlMap::r36s_go_super();
    println!("DARKZ Apex Input Rust 0.1.0");
    println!("target: R36S / ArkOS / {}x{}", SCREEN_WIDTH, SCREEN_HEIGHT);
    println!("right stick ABS axes: {:?}", map.right_stick_axes());
    println!("Rust core bootstrap; Linux evdev/uinput adapter is the next milestone.");
}
