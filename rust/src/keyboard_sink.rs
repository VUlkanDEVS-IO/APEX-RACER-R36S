//! Linux virtual keyboard sink for the focused SDL/Unity input path.
use std::{fs::OpenOptions,io::{self,Write},mem,os::{fd::AsRawFd,raw::c_char},ptr,slice};
const EV_SYN:u16=0; const EV_KEY:u16=1; const SYN_REPORT:u16=0;
const UI_SET_EVBIT:libc::c_ulong=0x4004_5564; const UI_SET_KEYBIT:libc::c_ulong=0x4004_5565;
const UI_DEV_CREATE:libc::c_ulong=0x5501; const UI_DEV_DESTROY:libc::c_ulong=0x5502;
const KEY_MAX:usize=0x2ff;
#[repr(C)] #[derive(Clone,Copy)] struct InputId{bustype:u16,vendor:u16,product:u16,version:u16}
#[repr(C)] struct UInputUserDev{name:[c_char;80],id:InputId,ff_effects_max:u32,absmax:[i32;64],absmin:[i32;64],absfuzz:[i32;64],absflat:[i32;64]}
#[repr(C)] #[derive(Clone,Copy)] struct InputEvent{time:libc::timeval,type_:u16,code:u16,value:i32}
fn ev(t:u16,c:u16,v:i32)->InputEvent{let mut tv=libc::timeval{tv_sec:0,tv_usec:0};unsafe{libc::gettimeofday(&mut tv,ptr::null_mut());}InputEvent{time:tv,type_:t,code:c,value:v}}
fn keycode(c:char)->Option<(u16,bool)>{
 let lower=c.to_ascii_lowercase();
 let code=match lower {
 'a'=>30,'b'=>48,'c'=>46,'d'=>32,'e'=>18,'f'=>33,'g'=>34,'h'=>35,'i'=>23,'j'=>36,'k'=>37,'l'=>38,'m'=>50,'n'=>49,'o'=>24,'p'=>25,'q'=>16,'r'=>19,'s'=>31,'t'=>20,'u'=>22,'v'=>47,'w'=>17,'x'=>45,'y'=>21,'z'=>44,
 '1'|'!'=>2,'2'|'@'=>3,'3'|'#'=>4,'4'|'
 ' '=>57,'\n'=>28,'\t'=>15,'-'=>12,'='=>13,'['=>26,']'=>27,';'=>39,'\''=>40,','=>51,'.'=>52,'/'=>53,
 _=>return None
 };
 Some((code,c.is_ascii_uppercase() || "!@#$%^&*()_+{}:|\"<>?~".contains(c)))
}
pub struct UInputKeyboard{file:std::fs::File,created:bool}
impl UInputKeyboard{
 pub fn create(path:&str)->io::Result<Self>{
  let file=OpenOptions::new().write(true).open(path)?;
  let call=|req:libc::c_ulong,val:libc::c_int|->io::Result<()>{if unsafe{libc::ioctl(file.as_raw_fd(),req,val)}<0{Err(io::Error::last_os_error())}else{Ok(())}};
  call(UI_SET_EVBIT,EV_SYN as i32)?; call(UI_SET_EVBIT,EV_KEY as i32)?;
  for code in 1..=KEY_MAX{call(UI_SET_KEYBIT,code as i32)?;}
  let mut d:UInputUserDev=unsafe{mem::zeroed()};
  for (dst,src) in d.name.iter_mut().zip(b"DARKZ Apex Virtual Keyboard"){*dst=*src as c_char;}
  d.id=InputId{bustype:3,vendor:0xd36a,product:2,version:1};
  let bytes=unsafe{slice::from_raw_parts((&d as *const UInputUserDev).cast::<u8>(),mem::size_of::<UInputUserDev>())};
  let mut w=&file; w.write_all(bytes)?;
  if unsafe{libc::ioctl(file.as_raw_fd(),UI_DEV_CREATE,0)}<0{return Err(io::Error::last_os_error());}
  Ok(Self{file,created:true})
 }
 fn batch(&mut self,events:&[InputEvent])->io::Result<()>{
  let mut all=events.to_vec(); all.push(ev(EV_SYN,SYN_REPORT,0));
  let bytes=unsafe{slice::from_raw_parts(all.as_ptr().cast::<u8>(),all.len()*mem::size_of::<InputEvent>())};
  let mut w=&self.file; w.write_all(bytes)
 }
 pub fn press(&mut self,code:u16)->io::Result<()>{self.batch(&[ev(EV_KEY,code,1)])}
 pub fn release(&mut self,code:u16)->io::Result<()>{self.batch(&[ev(EV_KEY,code,0)])}
 pub fn type_text(&mut self,text:&str)->io::Result<usize>{
  let mut count=0;
  for ch in text.chars(){
   let Some((code,shift))=keycode(ch) else {continue};
   let mut down=Vec::with_capacity(2); if shift{down.push(ev(EV_KEY,42,1));} down.push(ev(EV_KEY,code,1)); self.batch(&down)?;
   let mut up=Vec::with_capacity(2); up.push(ev(EV_KEY,code,0)); if shift{up.push(ev(EV_KEY,42,0));} self.batch(&up)?; count+=1;
  } Ok(count)
 }
}
impl Drop for UInputKeyboard{fn drop(&mut self){if self.created{let _=unsafe{libc::ioctl(self.file.as_raw_fd(),UI_DEV_DESTROY,0)};self.created=false;}}}
=>5,'5'|'%'=>6,'6'|'^'=>7,'7'|'&'=>8,'8'|'*'=>9,'9'|'('=>10,'0'|')'=>11,
 ' '=>57,'\n'=>28,'\t'=>15,'-'=>12,'='=>13,'['=>26,']'=>27,';'=>39,'\''=>40,','=>51,'.'=>52,'/'=>53,
 _=>return None
 };
 Some((code,c.is_ascii_uppercase()))
}
pub struct UInputKeyboard{file:std::fs::File,created:bool}
impl UInputKeyboard{
 pub fn create(path:&str)->io::Result<Self>{
  let file=OpenOptions::new().write(true).open(path)?;
  let call=|req:libc::c_ulong,val:libc::c_int|->io::Result<()>{if unsafe{libc::ioctl(file.as_raw_fd(),req,val)}<0{Err(io::Error::last_os_error())}else{Ok(())}};
  call(UI_SET_EVBIT,EV_SYN as i32)?; call(UI_SET_EVBIT,EV_KEY as i32)?;
  for code in 1..=KEY_MAX{call(UI_SET_KEYBIT,code as i32)?;}
  let mut d:UInputUserDev=unsafe{mem::zeroed()};
  for (dst,src) in d.name.iter_mut().zip(b"DARKZ Apex Virtual Keyboard"){*dst=*src as c_char;}
  d.id=InputId{bustype:3,vendor:0xd36a,product:2,version:1};
  let bytes=unsafe{slice::from_raw_parts((&d as *const UInputUserDev).cast::<u8>(),mem::size_of::<UInputUserDev>())};
  let mut w=&file; w.write_all(bytes)?;
  if unsafe{libc::ioctl(file.as_raw_fd(),UI_DEV_CREATE,0)}<0{return Err(io::Error::last_os_error());}
  Ok(Self{file,created:true})
 }
 fn batch(&mut self,events:&[InputEvent])->io::Result<()>{
  let mut all=events.to_vec(); all.push(ev(EV_SYN,SYN_REPORT,0));
  let bytes=unsafe{slice::from_raw_parts(all.as_ptr().cast::<u8>(),all.len()*mem::size_of::<InputEvent>())};
  let mut w=&self.file; w.write_all(bytes)
 }
 pub fn press(&mut self,code:u16)->io::Result<()>{self.batch(&[ev(EV_KEY,code,1)])}
 pub fn release(&mut self,code:u16)->io::Result<()>{self.batch(&[ev(EV_KEY,code,0)])}
 pub fn type_text(&mut self,text:&str)->io::Result<usize>{
  let mut count=0;
  for ch in text.chars(){
   let Some((code,shift))=keycode(ch) else {continue};
   let mut down=Vec::with_capacity(2); if shift{down.push(ev(EV_KEY,42,1));} down.push(ev(EV_KEY,code,1)); self.batch(&down)?;
   let mut up=Vec::with_capacity(2); up.push(ev(EV_KEY,code,0)); if shift{up.push(ev(EV_KEY,42,0));} self.batch(&up)?; count+=1;
  } Ok(count)
 }
}
impl Drop for UInputKeyboard{fn drop(&mut self){if self.created{let _=unsafe{libc::ioctl(self.file.as_raw_fd(),UI_DEV_DESTROY,0)};self.created=false;}}}
