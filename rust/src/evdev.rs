//! Non-grabbing Linux evdev reader with automatic GO-Super discovery.
use std::{fs::{self, File, OpenOptions}, io, os::fd::AsRawFd, os::unix::fs::OpenOptionsExt, path::PathBuf, mem, ptr};

const EVIOCGNAME_LEN: usize = 256;
const EVIOCGID: libc::c_ulong = (2u64 << 30 | (8u64 << 16) | ((b'E' as u64) << 8) | 0x02) as libc::c_ulong;
const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;
const EV_SYN: u16 = 0;
const SYN_DROPPED: u16 = 3;
const EVIOCGABS_BASE: u64 = 0x8018_4540;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct InputId { bustype: u16, vendor: u16, product: u16, version: u16 }
#[repr(C)]
#[derive(Clone, Copy)]
struct InputEvent { time: libc::timeval, type_: u16, code: u16, value: i32 }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EvdevEvent { pub event_type: u16, pub code: u16, pub value: i32, pub timestamp_ms: i64 }
impl EvdevEvent {
    pub fn is_key(&self) -> bool { self.event_type == EV_KEY }
    pub fn is_axis(&self) -> bool { self.event_type == EV_ABS }
    pub fn is_syn_dropped(&self) -> bool { self.event_type == EV_SYN && self.code == SYN_DROPPED }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AxisInfo { pub value:i32, pub min:i32, pub max:i32, pub fuzz:i32, pub flat:i32, pub resolution:i32 }

pub struct EvdevReader {
    file: File,
    path: PathBuf,
    name: String,
    vendor: u16,
    product: u16,
    remainder: Vec<u8>,
}
impl EvdevReader {
    pub fn open(path: &str) -> io::Result<Self> {
        let file = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC).open(path)?;
        Self::from_file(file, PathBuf::from(path))
    }

    pub fn find_go_super() -> io::Result<Self> {
        let mut paths: Vec<PathBuf> = fs::read_dir("/dev/input")?
            .filter_map(Result::ok).map(|e| e.path())
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("event")))
            .collect();
        paths.sort();
        for path in paths {
            let file = match OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC).open(&path) {
                Ok(f) => f, Err(_) => continue,
            };
            let reader = match Self::from_file(file, path) { Ok(r) => r, Err(_) => continue };
            let identity=reader.name.to_ascii_lowercase().contains("go-super") || (reader.vendor == 0x484b && reader.product == 0x1100);
            let axes=reader.supported_codes(EV_ABS,0x3f).map(|v|v.contains(&3)&&v.contains(&4)).unwrap_or(false);
            if identity && axes { return Ok(reader); }
        }
        Err(io::Error::new(io::ErrorKind::NotFound, "GO-Super Gamepad not found in /dev/input"))
    }

    fn from_file(file: File, path: PathBuf) -> io::Result<Self> {
        let mut name_buf = [0 as libc::c_char; EVIOCGNAME_LEN];
        let request = ((2u64 << 30) | ((EVIOCGNAME_LEN as u64) << 16) | ((b'E' as u64) << 8) | 0x06) as libc::c_ulong;
        let rc = unsafe { libc::ioctl(file.as_raw_fd(), request, name_buf.as_mut_ptr()) };
        if rc < 0 { return Err(io::Error::last_os_error()); }
        let name = unsafe { std::ffi::CStr::from_ptr(name_buf.as_ptr()) }.to_string_lossy().into_owned();
        let mut id = InputId::default();
        let rc = unsafe { libc::ioctl(file.as_raw_fd(), EVIOCGID, &mut id as *mut InputId) };
        if rc < 0 { return Err(io::Error::last_os_error()); }
        Ok(Self { file, path, name, vendor:id.vendor, product:id.product, remainder:Vec::new() })
    }

    pub fn path(&self) -> &std::path::Path { &self.path }
    pub fn as_raw_fd(&self) -> i32 { self.file.as_raw_fd() }
    pub fn supported_codes(&self,event_type:u16,max_code:u16)->io::Result<Vec<u16>> {
        let mut bits=[0u8;96];
        let request=((2u64<<30)|((bits.len() as u64)<<16)|((b'E' as u64)<<8)|(0x20+event_type as u64)) as libc::c_ulong;
        let rc=unsafe{libc::ioctl(self.file.as_raw_fd(),request,bits.as_mut_ptr())};
        if rc<0{return Err(io::Error::last_os_error());}
        Ok((0..=max_code).filter(|code|bits[*code as usize/8]&(1u8<<(*code as usize%8))!=0).collect())
    }
    pub fn axis_info(&self, code:u16) -> io::Result<AxisInfo> {
        let mut info=AxisInfo::default();
        let request=(EVIOCGABS_BASE + code as u64) as libc::c_ulong;
        let rc=unsafe {libc::ioctl(self.file.as_raw_fd(),request,&mut info as *mut AxisInfo)};
        if rc<0 {Err(io::Error::last_os_error())} else {Ok(info)}
    }
    pub fn name(&self) -> &str { &self.name }
    pub fn vendor_product(&self) -> (u16, u16) { (self.vendor, self.product) }

    /// Drain every currently available event. No EVIOCGRAB is performed.
    pub fn read_available(&mut self) -> io::Result<Vec<EvdevEvent>> {
        let mut raw = [0u8; mem::size_of::<InputEvent>() * 64];
        let mut out = Vec::with_capacity(64);
        loop {
            let n = unsafe { libc::read(self.file.as_raw_fd(), raw.as_mut_ptr().cast(), raw.len()) };
            if n == 0 { return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "evdev device disconnected")); }
            if n < 0 {
                let err = io::Error::last_os_error();
                if err.kind() == io::ErrorKind::WouldBlock { break; }
                if err.kind() == io::ErrorKind::Interrupted { continue; }
                return Err(err);
            }
            self.remainder.extend_from_slice(&raw[..n as usize]);
            let event_size = mem::size_of::<InputEvent>();
            let complete = self.remainder.len() / event_size;
            for index in 0..complete {
                let offset = index * event_size;
                let event = unsafe { ptr::read_unaligned(self.remainder.as_ptr().add(offset).cast::<InputEvent>()) };
                out.push(EvdevEvent {
                    event_type:event.type_, code:event.code, value:event.value,
                    timestamp_ms:(event.time.tv_sec as i64) * 1000 + (event.time.tv_usec as i64) / 1000,
                });
            }
            let consumed = complete * event_size;
            self.remainder.drain(..consumed);
        }
        Ok(out)
    }
}
