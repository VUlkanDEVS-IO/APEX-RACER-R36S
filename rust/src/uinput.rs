//! Linux uinput Type-B touchscreen sink. Emits direct-touch contacts only:
//! no REL_X/REL_Y, BTN_LEFT, or independent mouse pointer is created.
use crate::touch::ContactEvent;
use std::{fs::{File, OpenOptions}, io::{self, Write}, mem, os::fd::AsRawFd, os::raw::c_char, ptr, slice};

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;
const SYN_REPORT: u16 = 0;
const BTN_TOUCH: u16 = 330;
const ABS_MT_SLOT: u16 = 47;
const ABS_MT_POSITION_X: u16 = 53;
const ABS_MT_POSITION_Y: u16 = 54;
const ABS_MT_TRACKING_ID: u16 = 57;
const INPUT_PROP_DIRECT: libc::c_int = 1;
const UI_SET_EVBIT: libc::c_ulong = 0x4004_5564;
const UI_SET_KEYBIT: libc::c_ulong = 0x4004_5565;
const UI_SET_ABSBIT: libc::c_ulong = 0x4004_5567;
const UI_SET_PROPBIT: libc::c_ulong = 0x4004_556e;
const UI_DEV_CREATE: libc::c_ulong = 0x5501;
const UI_DEV_DESTROY: libc::c_ulong = 0x5502;
const ABS_CNT: usize = 64;

#[repr(C)]
#[derive(Clone, Copy)]
struct InputId { bustype: u16, vendor: u16, product: u16, version: u16 }
#[repr(C)]
struct UInputUserDev {
    name: [c_char; 80],
    id: InputId,
    ff_effects_max: u32,
    absmax: [i32; ABS_CNT],
    absmin: [i32; ABS_CNT],
    absfuzz: [i32; ABS_CNT],
    absflat: [i32; ABS_CNT],
}
#[repr(C)]
#[derive(Clone, Copy)]
struct InputEvent { time: libc::timeval, type_: u16, code: u16, value: i32 }

fn ioctl0(file: &File, request: libc::c_ulong) -> io::Result<()> {
    let rc = unsafe { libc::ioctl(file.as_raw_fd(), request, 0) };
    if rc < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}
fn ioctl_int(file: &File, request: libc::c_ulong, value: libc::c_int) -> io::Result<()> {
    let rc = unsafe { libc::ioctl(file.as_raw_fd(), request, value) };
    if rc < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}
fn event(type_: u16, code: u16, value: i32) -> InputEvent {
    let mut time = libc::timeval { tv_sec: 0, tv_usec: 0 };
    unsafe { libc::gettimeofday(&mut time, ptr::null_mut()); }
    InputEvent { time, type_, code, value }
}

pub struct UInputTouch {
    file: File,
    active: Vec<bool>,
    created: bool,
}
impl UInputTouch {
    pub fn create(path: &str, width: u16, height: u16, max_contacts: usize) -> io::Result<Self> {
        if width == 0 || height == 0 || max_contacts == 0 || max_contacts > 10 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid touchscreen geometry"));
        }
        let file = OpenOptions::new().write(true).open(path)?;
        ioctl_int(&file, UI_SET_EVBIT, EV_SYN as i32)?;
        ioctl_int(&file, UI_SET_EVBIT, EV_KEY as i32)?;
        ioctl_int(&file, UI_SET_EVBIT, EV_ABS as i32)?;
        ioctl_int(&file, UI_SET_KEYBIT, BTN_TOUCH as i32)?;
        for code in [ABS_MT_SLOT, ABS_MT_TRACKING_ID, ABS_MT_POSITION_X, ABS_MT_POSITION_Y] {
            ioctl_int(&file, UI_SET_ABSBIT, code as i32)?;
        }
        ioctl_int(&file, UI_SET_PROPBIT, INPUT_PROP_DIRECT)?;

        let mut setup: UInputUserDev = unsafe { mem::zeroed() };
        let name = b"DARKZ Apex Virtual Touchscreen";
        for (dst, src) in setup.name.iter_mut().zip(name.iter()) { *dst = *src as c_char; }
        setup.id = InputId { bustype: 0x03, vendor: 0xd36a, product: 0x0001, version: 1 };
        setup.absmin[ABS_MT_SLOT as usize] = 0;
        setup.absmax[ABS_MT_SLOT as usize] = max_contacts as i32 - 1;
        setup.absmin[ABS_MT_TRACKING_ID as usize] = 0;
        setup.absmax[ABS_MT_TRACKING_ID as usize] = 65535;
        setup.absmin[ABS_MT_POSITION_X as usize] = 0;
        setup.absmax[ABS_MT_POSITION_X as usize] = width as i32 - 1;
        setup.absmin[ABS_MT_POSITION_Y as usize] = 0;
        setup.absmax[ABS_MT_POSITION_Y as usize] = height as i32 - 1;
        let bytes = unsafe { slice::from_raw_parts((&setup as *const UInputUserDev).cast::<u8>(), mem::size_of::<UInputUserDev>()) };
        let mut writer = &file;
        writer.write_all(bytes)?;
        ioctl0(&file, UI_DEV_CREATE)?;
        Ok(Self { file, active: vec![false; max_contacts], created: true })
    }

    /// Serialize a complete event batch and terminate it with one SYN_REPORT.
    pub fn emit(&mut self, events: &[ContactEvent]) -> io::Result<()> {
        let mut now=libc::timeval{tv_sec:0,tv_usec:0};
        unsafe{libc::gettimeofday(&mut now,ptr::null_mut());}
        let mut out = Vec::with_capacity(events.len() * 4 + 2);
        for item in events {
            match *item {
                ContactEvent::Down { slot, tracking_id, x, y } => {
                    let i = slot as usize;
                    if i >= self.active.len() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "slot out of range")); }
                    out.push(event(now, EV_ABS, ABS_MT_SLOT, slot as i32));
                    out.push(event(now, EV_ABS, ABS_MT_TRACKING_ID, tracking_id));
                    out.push(event(now, EV_ABS, ABS_MT_POSITION_X, x as i32));
                    out.push(event(now, EV_ABS, ABS_MT_POSITION_Y, y as i32));
                    self.active[i] = true;
                    if self.active.iter().filter(|v| **v).count() == 1 { out.push(event(now, EV_KEY, BTN_TOUCH, 1)); }
                }
                ContactEvent::Move { slot, x, y } => {
                    if slot as usize >= self.active.len() || !self.active[slot as usize] { continue; }
                    out.push(event(EV_ABS, ABS_MT_SLOT, slot as i32));
                    out.push(event(EV_ABS, ABS_MT_POSITION_X, x as i32));
                    out.push(event(EV_ABS, ABS_MT_POSITION_Y, y as i32));
                }
                ContactEvent::Up { slot, .. } => {
                    let i = slot as usize;
                    if i >= self.active.len() || !self.active[i] { continue; }
                    out.push(event(EV_ABS, ABS_MT_SLOT, slot as i32));
                    out.push(event(EV_ABS, ABS_MT_TRACKING_ID, -1));
                    self.active[i] = false;
                    if !self.active.iter().any(|v| *v) { out.push(event(EV_KEY, BTN_TOUCH, 0)); }
                }
            }
        }
        if !out.is_empty() {
            out.push(event(now, EV_SYN, SYN_REPORT, 0));
            let bytes = unsafe { slice::from_raw_parts(out.as_ptr().cast::<u8>(), out.len() * mem::size_of::<InputEvent>()) };
            let mut writer = &self.file;
            writer.write_all(bytes)?;
        }
        Ok(())
    }

    pub fn release_all(&mut self) -> io::Result<()> {
        let mut events = Vec::new();
        for (slot, active) in self.active.iter_mut().enumerate() {
            if *active {
                events.push(ContactEvent::Up { slot: slot as u8, tracking_id: -1 });
            }
        }
        self.emit(&events)
    }
}
impl Drop for UInputTouch {
    fn drop(&mut self) {
        let _ = self.release_all();
        if self.created { let _ = ioctl0(&self.file, UI_DEV_DESTROY); self.created = false; }
    }
}
