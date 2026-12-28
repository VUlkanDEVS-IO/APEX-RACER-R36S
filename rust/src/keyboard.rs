//! Bounded virtual keyboard model with grid navigation and text editing.
//! Rendering and Unity/IME delivery are platform adapters, not simulated here.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KeyboardResult { Changed(String), Submit(String), Cancel }

const ROWS: [&[&str]; 4] = [
    &["1","2","3","4","5","6","7","8","9","0"],
    &["q","w","e","r","t","y","u","i","o","p"],
    &["a","s","d","f","g","h","j","k","l","BACK"],
    &["SHIFT","z","x","c","v","b","n","m","SPACE","ENTER"],
];

pub struct VirtualKeyboard {
    text: String,
    shift: bool,
    max_bytes: usize,
    visible: bool,
    row: usize,
    col: usize,
}
impl Default for VirtualKeyboard { fn default() -> Self { Self::new() } }
impl VirtualKeyboard {
    pub fn new() -> Self {
        Self { text:String::new(), shift:false, max_bytes:128, visible:false, row:0, col:0 }
    }
    pub fn open(&mut self) { self.visible=true; }
    pub fn close(&mut self) { self.visible=false; }
    pub fn is_visible(&self) -> bool { self.visible }
    pub fn text(&self) -> &str { &self.text }
    pub fn selected(&self) -> (usize, usize) { (self.row, self.col) }
    pub fn selected_key(&self) -> &'static str { ROWS[self.row][self.col] }
    pub fn move_cursor(&mut self, dx: i8, dy: i8) {
        self.row = (self.row as isize + dy as isize).rem_euclid(ROWS.len() as isize) as usize;
        self.col = (self.col as isize + dx as isize).rem_euclid(ROWS[self.row].len() as isize) as usize;
    }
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
        if key == "BACK" { self.backspace(); }
        else if key == "SPACE" { self.space(); }
        else if key == "SHIFT" { self.toggle_shift(); }
        else if key == "ENTER" { self.visible=false; }
        else if key.chars().count() == 1 {
            if self.shift {
                let shifted = match key { "1"=>"!", "2"=>"@", "3"=>"#", "4"=>"$", "5"=>"%", "6"=>"^", "7"=>"&", "8"=>"*", "9"=>"(", "0"=>")", "-"=>"_", "="=>"+", _=>"" };
                if shifted.is_empty() { self.append(&key.to_uppercase()); } else { self.append(shifted); }
            } else { self.append(key); }
        }
    }
    pub fn activate_selected(&mut self) { let key = self.selected_key(); self.press(key); }
    pub fn submit(&mut self) -> KeyboardResult { self.visible=false; KeyboardResult::Submit(self.text.clone()) }
    pub fn cancel(&mut self) -> KeyboardResult { self.visible=false; KeyboardResult::Cancel }
    fn append(&mut self, value: &str) {
        if self.text.len() + value.len() <= self.max_bytes { self.text.push_str(value); }
    }
}

#[cfg(test)]
mod symbol_tests {
    use super::*;
    #[test]
    fn shift_number_row_produces_email_symbols() {
        let mut kb=VirtualKeyboard::new();
        kb.toggle_shift();
        kb.press("2");
        assert_eq!(kb.text(),"@");
        kb.press("SHIFT");
        kb.press(".");
        assert_eq!(kb.text(),"@.");
    }
}
