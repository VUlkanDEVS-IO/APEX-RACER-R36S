//! Button/axis gesture state machine. One physical pointer can drive one or two
//! independent virtual contacts; pinch distance is controlled by the right stick.
use crate::{geometry::ScreenTransform,touch::{ContactEvent,TouchEngine}};
use std::time::{Duration,Instant};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum GestureButton { Tap, DoubleTap, HoldDrag, SecondaryContact, ToggleKeyboard }
#[derive(Clone,Copy,Debug)]
struct Pointer { x:i32,y:i32,down:bool,last_tap:Option<Instant>,last_emit:Instant }
pub struct GestureEngine {
    transform:ScreenTransform, touch:TouchEngine, pointer:Pointer,
    second_active:bool, pinch_radius:i32, keyboard_toggle:bool,
    pending_double:Option<Instant>, double_release:Option<Instant>,
}
impl GestureEngine {
    pub fn new(transform:ScreenTransform)->Self {
        Self{transform,touch:TouchEngine::new(transform.width,transform.height,2).expect("valid display geometry"),
            pointer:Pointer{x:0,y:0,down:false,last_tap:None,last_emit:Instant::now()},
            second_active:false,pinch_radius:48,keyboard_toggle:false,pending_double:None,double_release:None}
    }
    pub fn pointer_move(&mut self,raw_x:i32,raw_y:i32)->Result<(), &'static str>{
        self.pointer.x=raw_x; self.pointer.y=raw_y;
        if self.pointer.down {
            let (x,y)=self.transform.map(raw_x,raw_y);
            self.touch.move_to(0,x as i32,y as i32)?;
            if self.second_active {
                let r=self.pinch_radius.clamp(12,180);
                self.touch.move_to(1,(x as i32+r).clamp(0,self.transform.width as i32-1),(y as i32+r/2).clamp(0,self.transform.height as i32-1))?;
            }
        }
        Ok(())
    }
    pub fn button(&mut self,button:GestureButton,pressed:bool)->Result<(), &'static str>{
        match button {
            GestureButton::Tap if pressed => self.begin_primary()?,
            GestureButton::Tap => self.end_primary()?,
            GestureButton::DoubleTap if pressed => { self.begin_primary()?; },
            GestureButton::DoubleTap => { self.end_primary()?; self.pending_double=Some(Instant::now()+Duration::from_millis(90)); },
            GestureButton::HoldDrag if pressed => self.begin_primary()?,
            GestureButton::HoldDrag => self.end_primary()?,
            GestureButton::SecondaryContact if pressed => self.begin_secondary()?,
            GestureButton::SecondaryContact => self.end_secondary()?,
            GestureButton::ToggleKeyboard if pressed => self.keyboard_toggle=!self.keyboard_toggle,
            GestureButton::ToggleKeyboard => {},
        }
        Ok(())
    }
    fn begin_primary(&mut self)->Result<(), &'static str>{
        if self.pointer.down { return Ok(()); }
        let (x,y)=self.transform.map(self.pointer.x,self.pointer.y);
        self.touch.down(0,x as i32,y as i32)?; self.pointer.down=true; self.pointer.last_emit=Instant::now(); Ok(())
    }
    fn end_primary(&mut self)->Result<(), &'static str>{
        if self.pointer.down { if self.second_active {self.end_secondary()?;} self.touch.up(0)?; self.pointer.down=false; }
        Ok(())
    }
    fn begin_secondary(&mut self)->Result<(), &'static str>{
        if !self.pointer.down || self.second_active {return Ok(());}
        let (x,y)=self.transform.map(self.pointer.x,self.pointer.y);
        let r=self.pinch_radius;
        self.touch.down(1,(x as i32+r).clamp(0,self.transform.width as i32-1),(y as i32+r/2).clamp(0,self.transform.height as i32-1))?;
        self.second_active=true; Ok(())
    }
    fn end_secondary(&mut self)->Result<(), &'static str>{
        if self.second_active {self.touch.up(1)?; self.second_active=false;} Ok(())
    }
    pub fn pinch(&mut self,delta:i32)->Result<(), &'static str>{
        self.pinch_radius=(self.pinch_radius+delta).clamp(12,180);
        if self.second_active {
            let (x,y)=self.transform.map(self.pointer.x,self.pointer.y);
            let r=self.pinch_radius;
            self.touch.move_to(1,(x as i32+r).clamp(0,self.transform.width as i32-1),(y as i32+r/2).clamp(0,self.transform.height as i32-1))?;
        } Ok(())
    }
    pub fn secondary_move(&mut self,raw_x:i32,raw_y:i32)->Result<(), &'static str>{
        if self.second_active { let (x,y)=self.transform.map(raw_x,raw_y); self.touch.move_to(1,x as i32,y as i32)?; } Ok(())
    }
    pub fn secondary_move_screen(&mut self,x:i32,y:i32)->Result<(), &'static str>{
        if self.second_active { self.touch.move_to(1,x.clamp(0,self.transform.width as i32-1),y.clamp(0,self.transform.height as i32-1))?; } Ok(())
    }
    pub fn tick(&mut self)->Result<(), &'static str>{
        let now=Instant::now();
        if self.pending_double.is_some_and(|t|now>=t) { self.pending_double=None; self.begin_primary()?; self.double_release=Some(now+Duration::from_millis(45)); }
        if self.double_release.is_some_and(|t|now>=t) { self.double_release=None; self.end_primary()?; }
        Ok(())
    }
    pub fn keyboard_visible(&self)->bool {self.keyboard_toggle}
    pub fn drain(&mut self)->Vec<ContactEvent>{self.touch.drain()}
    pub fn release_all(&mut self){
        self.touch.release_all(); self.pointer.down=false; self.second_active=false;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn primary_drag_and_second_contact_have_separate_ids(){
        let mut g=GestureEngine::new(ScreenTransform::r36s_default());
        g.pointer_move(0,0).unwrap(); g.button(GestureButton::HoldDrag,true).unwrap();
        g.pointer_move(500,500).unwrap(); g.button(GestureButton::SecondaryContact,true).unwrap();
        let events=g.drain();
        assert!(matches!(events[0],ContactEvent::Down{slot:0,..}));
        assert!(events.iter().any(|e|matches!(e,ContactEvent::Down{slot:1,..})));
        g.pinch(-20).unwrap(); g.release_all();
        assert_eq!(g.drain().iter().filter(|e|matches!(e,ContactEvent::Up{..})).count(),2);
    }
}
