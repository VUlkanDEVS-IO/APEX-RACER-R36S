//! Bounded virtual keyboard text model; rendering and Unity/IME delivery are adapters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KeyboardResult { Changed(String), Submit(String), Cancel }
pub struct VirtualKeyboard { text: String, shift: bool, max_bytes: usize, visible: bool }
impl Default for VirtualKeyboard { fn default() -> Self { Self::new() } }
impl VirtualKeyboard {
    pub fn new() -> Self { Self { text:String::new(), shift:false, max_bytes:128, visible:false } }
    pub fn open(&mut self) { self.visible=true; }
    pub fn close(&mut self) { self.visible=false; }
    pub fn is_visible(&self) -> bool { self.visible }
    pub fn text(&self) -> &str { &self.text }
    pub fn set_text(&mut self, value: &str) {
        self.text.clear();
        for ch in value.chars() {
            if self.text.len() + ch.len_utf8() > self.max_bytes { break; }
            self.text.push(ch);
        }
    }
    pub fn toggle_shift(&mut self) { self.shift = !self.shift; }
    pub fn backspace(&mut self) { self.text.pop(); }
    pub fn space(&mut self) { self.append(" "); }
    pub fn press(&mut self, key: &str) {
        if key.chars().count() == 1 {
            if self.shift { self.append(&key.to_uppercase()); } else { self.append(key); }
        }
    }
    pub fn submit(&mut self) -> KeyboardResult { self.visible=false; KeyboardResult::Submit(self.text.clone()) }
    pub fn cancel(&mut self) -> KeyboardResult { self.visible=false; KeyboardResult::Cancel }
    fn append(&mut self, value: &str) {
        if self.text.len() + value.len() <= self.max_bytes { self.text.push_str(value); }
    }
}
