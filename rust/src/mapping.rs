//! Physical Linux evdev mapping observed on the R36S GO-Super Gamepad (484b:1100).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct LinuxKey(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action { Tap, DoubleTap, HoldDrag, SecondaryContact, ToggleKeyboard, Back, Shift, Confirm }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AxisMap { pub x: u16, pub y: u16, pub min_x: i32, pub max_x: i32, pub min_y: i32, pub max_y: i32 }

#[derive(Clone, Debug)]
pub struct ControlMap { entries: Vec<(LinuxKey, Action)>, axes: AxisMap, deadzone: i32 }

impl ControlMap {
    pub fn r36s_go_super() -> Self {
        Self {
            entries: vec![
                (LinuxKey(304), Action::Tap),            // physical B / BTN_SOUTH
                (LinuxKey(305), Action::Tap),            // physical A / BTN_EAST
                (LinuxKey(307), Action::DoubleTap),      // physical X / BTN_NORTH
                (LinuxKey(308), Action::DoubleTap),      // physical Y / BTN_WEST
                (LinuxKey(311), Action::HoldDrag),       // R1 / BTN_TR
                (LinuxKey(310), Action::ToggleKeyboard), // L1 / BTN_TL (candidate)
            ],
            axes: AxisMap { x: 3, y: 4, min_x: -1800, max_x: 1800, min_y: -1800, max_y: 1800 },
            deadzone: 120,
        }
    }
    pub fn action_for(&self, key: LinuxKey) -> Option<Action> {
        self.entries.iter().find(|(code, _)| *code == key).map(|(_, action)| *action)
    }
    pub fn right_stick_axes(&self) -> (u16, u16) { (self.axes.x, self.axes.y) }
    pub fn axis_map(&self) -> AxisMap { self.axes }
    pub fn deadzone(&self) -> i32 { self.deadzone }
    pub fn normalize_axis(&self, raw: i32, min: i32, max: i32, extent: u16, invert: bool) -> u16 {
        if max <= min || extent == 0 { return 0; }
        let scaled = ((raw.clamp(min, max) - min) as i64 * extent.saturating_sub(1) as i64) / (max - min) as i64;
        let value = scaled.clamp(0, extent.saturating_sub(1) as i64) as u16;
        if invert { extent.saturating_sub(1).saturating_sub(value) } else { value }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coordinates_are_clamped_to_panel() {
        let map = ControlMap::r36s_go_super();
        assert_eq!(map.normalize_axis(9999, -1800, 1800, 640, false), 639);
        assert_eq!(map.normalize_axis(-9999, -1800, 1800, 480, false), 0);
    }
}
