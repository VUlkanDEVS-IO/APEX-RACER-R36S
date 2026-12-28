//! UNIX datagram publisher for the in-process NextOS SDL keyboard overlay.
use crate::keyboard::VirtualKeyboard;
use std::{io,mem,os::fd::RawFd};
const SOCKET_PATH:&[u8]=b"/tmp/darkz-apex-keyboard.sock\0";
pub struct KeyboardPublisher{fd:RawFd}
impl KeyboardPublisher{
    pub fn new()->io::Result<Self>{
        let fd=unsafe{libc::socket(libc::AF_UNIX,libc::SOCK_DGRAM|libc::SOCK_CLOEXEC|libc::SOCK_NONBLOCK,0)};
        if fd<0{return Err(io::Error::last_os_error());}
        Ok(Self{fd})
    }
    pub fn publish(&self,kb:&VirtualKeyboard)->io::Result<()>{
        let (row,col)=kb.selected();
        let text=kb.text().replace('|'," ").replace('\n'," ").replace('\r'," ");
        let msg=format!("KBD1|{}|{}|{}|{}",if kb.is_visible(){1}else{0},row,col,text);
        let mut addr:libc::sockaddr_un=unsafe{mem::zeroed()};
        addr.sun_family=libc::AF_UNIX as libc::sa_family_t;
        for (dst,src) in addr.sun_path.iter_mut().zip(SOCKET_PATH.iter()){*dst=*src as libc::c_char;}
        let len=(mem::size_of::<libc::sa_family_t>()+SOCKET_PATH.len()) as libc::socklen_t;
        let sent=unsafe{libc::sendto(self.fd,msg.as_ptr().cast(),msg.len(),libc::MSG_DONTWAIT,&addr as *const _ as *const libc::sockaddr,len)};
        if sent<0{let e=io::Error::last_os_error();if e.kind()==io::ErrorKind::NotFound||e.kind()==io::ErrorKind::WouldBlock{return Ok(());}return Err(e);}
        Ok(())
    }
}
impl Drop for KeyboardPublisher{fn drop(&mut self){unsafe{libc::close(self.fd);}}}
