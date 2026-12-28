//! DARKZ Apex input core. Platform I/O is separated from deterministic state machines.
pub mod keyboard;
#[cfg(target_os = "linux")]
pub mod keyboard_ipc;
#[cfg(target_os = "linux")]
pub mod keyboard_sink;
pub mod geometry;
pub mod gestures;
pub mod metrics;
#[cfg(target_os = "linux")]
pub mod evdev;
pub mod mapping;
pub mod touch;
#[cfg(target_os = "linux")]
pub mod uinput;

pub const SCREEN_WIDTH: u16 = 640;
pub const SCREEN_HEIGHT: u16 = 480;
pub const MAX_CONTACTS: usize = 10;

#[cfg(test)]
mod integration_tests {
    use crate::{keyboard::VirtualKeyboard, mapping::{Action, ControlMap, LinuxKey}, touch::{ContactEvent, TouchEngine}};

    #[test]
    fn r36s_mapping_is_explicit() {
        let map = ControlMap::r36s_go_super();
        assert_eq!(map.action_for(LinuxKey(304)), Some(Action::Tap));
        assert_eq!(map.action_for(LinuxKey(305)), Some(Action::Tap));
        assert_eq!(map.action_for(LinuxKey(307)), Some(Action::DoubleTap));
        assert_eq!(map.action_for(LinuxKey(308)), Some(Action::DoubleTap));
        assert_eq!(map.action_for(LinuxKey(311)), Some(Action::HoldDrag));
        assert_eq!(map.right_stick_axes(), (3, 4));
    }

    #[test]
    fn contacts_have_independent_tracking_ids() {
        let mut touch = TouchEngine::new(640, 480, 10).unwrap();
        let a = touch.down(0, 10, 20).unwrap();
        let b = touch.down(1, 500, 400).unwrap();
        assert_ne!(a, b);
        assert_eq!(touch.active_count(), 2);
        assert!(matches!(touch.drain().as_slice(), [ContactEvent::Down { slot: 0, .. }, ContactEvent::Down { slot: 1, .. }]));
        touch.up(0).unwrap();
        assert_eq!(touch.active_count(), 1);
        touch.release_all();
        assert_eq!(touch.active_count(), 0);
    }

    #[test]
    fn move_bursts_are_coalesced_without_losing_edges() {
        let mut touch = TouchEngine::new(640, 480, 2).unwrap();
        touch.down(0, 0, 0).unwrap();
        touch.drain();
        touch.move_to(0, 10, 10).unwrap();
        touch.move_to(0, 20, 20).unwrap();
        touch.move_to(0, 30, 30).unwrap();
        touch.up(0).unwrap();
        let events = touch.drain();
        assert!(matches!(events.as_slice(), [ContactEvent::Move { x: 30, y: 30, .. }, ContactEvent::Up { .. }]));
        assert_eq!(touch.take_coalesced_moves(), 2);
        assert!(touch.down(2, 1, 1).is_err());
    }

    #[test]
    fn keyboard_supports_editing_and_shift() {
        let mut kb = VirtualKeyboard::new();
        kb.press("a"); kb.press("b"); kb.backspace();
        assert_eq!(kb.text(), "a");
        kb.toggle_shift(); kb.press("c");
        assert_eq!(kb.text(), "aC");
        kb.space();
        assert_eq!(kb.text(), "aC ");
    }
}
