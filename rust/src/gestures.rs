//! Deterministic touch gesture state machine.
use crate::{geometry::ScreenTransform,touch::{ContactEvent,TouchEngine}};
use std::time::{Duration,Instant};

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum GestureButton { Tap, DoubleTap, HoldDrag, SecondaryContact }

pub struct GestureEngine {
    transform:ScreenTransform,
    touch:TouchEngine,
    raw_x:i32,
    raw_y:i32,
    primary_down:bool,
    second_active:bool,
    second_radius:i32,
    pending_double:Option<Instant>,
    double_release:Option<Instant>,
}
impl GestureEngine {
    pub fn new(transform:ScreenTransform)->Self {
        Self {
            touch:TouchEngine::new(transform.width,transform.height,2).expect("valid display geometry"),
            transform,raw_x:0,raw_y:0,primary_down:false,second_active:false,
            second_radius:48,pending_double:None,double_release:None,
        }
    }
    pub fn pointer_move(&mut self,raw_x:i32,raw_y:i32)->Result<(), &'static str>{
        self.raw_x=raw_x; self.raw_y=raw_y;
        if self.primary_down {
            let (x,y)=self.transform.map(raw_x,raw_y);
            self.touch.move_to(0,x as i32,y as i32)?;
        }
        Ok(())
    }
    pub fn button(&mut self,button:GestureButton,pressed:bool)->Result<(), &'static str>{
        match button {
            GestureButton::Tap|GestureButton::HoldDrag if pressed=>self.begin_primary()?,
            GestureButton::Tap|GestureButton::HoldDrag=>self.end_primary()?,
            GestureButton::DoubleTap if pressed=>self.begin_primary()?,
            GestureButton::DoubleTap=>{
                self.end_primary()?;
                self.pending_double=Some(Instant::now()+Duration::from_millis(90));
            },
            GestureButton::SecondaryContact if pressed=>self.begin_secondary()?,
            GestureButton::SecondaryContact=>self.end_secondary()?,
        }
        Ok(())
    }
    fn begin_primary(&mut self)->Result<(), &'static str>{
        if self.primary_down{return Ok(());}
        let (x,y)=self.transform.map(self.raw_x,self.raw_y);
        self.touch.down(0,x as i32,y as i32)?;
        self.primary_down=true; Ok(())
    }
    fn end_primary(&mut self)->Result<(), &'static str>{
        if self.primary_down {
            if self.second_active{self.end_secondary()?;}
            self.touch.up(0)?; self.primary_down=false;
        }
        Ok(())
    }
    fn begin_secondary(&mut self)->Result<(), &'static str>{
        if !self.primary_down||self.second_active{return Ok(());}
        let (x,y)=self.transform.map(self.raw_x,self.raw_y);
        let r=self.second_radius;
        self.touch.down(1,(x as i32+r).clamp(0,self.transform.width as i32-1),(y as i32+r/2).clamp(0,self.transform.height as i32-1))?;
        self.second_active=true; Ok(())
    }
    fn end_secondary(&mut self)->Result<(), &'static str>{
        if self.second_active{self.touch.up(1)?;self.second_active=false;} Ok(())
    }
    pub fn secondary_move_screen(&mut self,x:i32,y:i32)->Result<(), &'static str>{
        if self.second_active {
            self.touch.move_to(1,x.clamp(0,self.transform.width as i32-1),y.clamp(0,self.transform.height as i32-1))?;
        }
        Ok(())
    }
    pub fn pinch(&mut self,delta:i32)->Result<(), &'static str>{
        self.second_radius=(self.second_radius+delta).clamp(12,180);
        if self.second_active{
            let (x,y)=self.transform.map(self.raw_x,self.raw_y);
            let r=self.second_radius;
            self.touch.move_to(1,(x as i32+r).clamp(0,self.transform.width as i32-1),(y as i32+r/2).clamp(0,self.transform.height as i32-1))?;
        }
        Ok(())
    }
    pub fn tick(&mut self)->Result<(), &'static str>{
        let now=Instant::now();
        if self.pending_double.is_some_and(|t|now>=t){
            self.pending_double=None; self.begin_primary()?;
            self.double_release=Some(now+Duration::from_millis(45));
        }
        if self.double_release.is_some_and(|t|now>=t){
            self.double_release=None; self.end_primary()?;
        }
        Ok(())
    }
    pub fn drain(&mut self)->Vec<ContactEvent>{self.touch.drain()}
    pub fn take_coalesced_moves(&mut self)->u64{self.touch.take_coalesced_moves()}
    pub fn release_all(&mut self){
        self.touch.release_all();self.primary_down=false;self.second_active=false;
        self.pending_double=None;self.double_release=None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn primary_and_second_contact_are_independent(){
        let mut g=GestureEngine::new(ScreenTransform::r36s_default());
        g.pointer_move(0,0).unwrap();g.button(GestureButton::HoldDrag,true).unwrap();
        g.button(GestureButton::SecondaryContact,true).unwrap();
        let events=g.drain();
        assert!(matches!(events[0],ContactEvent::Down{slot:0,..}));
        assert!(matches!(events[1],ContactEvent::Down{slot:1,..}));
        g.secondary_move_screen(500,400).unwrap();g.release_all();
        assert_eq!(g.drain().iter().filter(|e|matches!(e,ContactEvent::Up{..})).count(),2);
    }
    #[test] fn double_tap_emits_two_down_up_cycles(){
        let mut g=GestureEngine::new(ScreenTransform::r36s_default());
        g.button(GestureButton::DoubleTap,true).unwrap();
        g.button(GestureButton::DoubleTap,false).unwrap();
        let first=g.drain();
        assert_eq!(first.iter().filter(|e|matches!(e,ContactEvent::Down{..})).count(),1);
        std::thread::sleep(Duration::from_millis(95));g.tick().unwrap();
        std::thread::sleep(Duration::from_millis(50));g.tick().unwrap();
        let second=g.drain();
        assert_eq!(second.iter().filter(|e|matches!(e,ContactEvent::Down{..})).count(),1);
        assert_eq!(second.iter().filter(|e|matches!(e,ContactEvent::Up{..})).count(),1);
    }
}
