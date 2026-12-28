use darkz_apex_input::{
    evdev::{EvdevEvent,EvdevReader},
    geometry::{AxisCalibration,ScreenTransform},
    gestures::{GestureButton,GestureEngine},
    keyboard::VirtualKeyboard,
    keyboard_ipc::KeyboardPublisher,
    keyboard_sink::UInputKeyboard,
    metrics::Metrics,
    
    touch::TouchEngine,
    uinput::UInputTouch,
    SCREEN_HEIGHT,SCREEN_WIDTH,
};
use std::{io,thread,time::{Duration,Instant}};
use std::sync::atomic::{AtomicBool,Ordering};
const EV_KEY:u16=1; const EV_ABS:u16=3; const EV_SYN:u16=0; const SYN_DROPPED:u16=3;
const BTN_SOUTH:u16=304; const BTN_EAST:u16=305; const BTN_NORTH:u16=307; const BTN_WEST:u16=308;
const BTN_TL:u16=310; const BTN_TR:u16=311; const BTN_SELECT:u16=314; const BTN_START:u16=315;
const KEY_UP:u16=103; const KEY_DOWN:u16=108; const KEY_LEFT:u16=105; const KEY_RIGHT:u16=106;
const BTN_DPAD_UP:u16=544; const BTN_DPAD_DOWN:u16=545; const BTN_DPAD_LEFT:u16=546; const BTN_DPAD_RIGHT:u16=547;
const KEY_BACKSPACE:u16=14; const KEY_ENTER:u16=28; const KEY_ESC:u16=1;
static RUNNING:AtomicBool=AtomicBool::new(true);
extern "C" fn stop_signal(_:libc::c_int){RUNNING.store(false,Ordering::Relaxed);}
fn monotonic_ms()->i64{let mut ts=libc::timespec{tv_sec:0,tv_nsec:0};unsafe{libc::clock_gettime(libc::CLOCK_MONOTONIC,&mut ts);}ts.tv_sec as i64*1000+ts.tv_nsec as i64/1_000_000}

fn calibration(min:i32,max:i32,flat:i32)->AxisCalibration {
    let center=((min as i64+max as i64)/2) as i32;
    AxisCalibration{min,center,max,deadzone:flat.max(48),invert:false}
}
fn env_i32(name:&str,default:i32)->i32{std::env::var(name).ok().and_then(|v|v.parse().ok()).unwrap_or(default)}
fn env_f32(name:&str,default:f32)->f32{std::env::var(name).ok().and_then(|v|v.parse::<f32>().ok()).filter(|v|v.is_finite()).unwrap_or(default)}
fn env_bool(name:&str,default:bool)->bool{std::env::var(name).ok().map(|v|matches!(v.as_str(),"1"|"true"|"yes"|"on")).unwrap_or(default)}
fn axis_or_default(reader:&EvdevReader,code:u16)->AxisCalibration{
    reader.axis_info(code).map(|a|calibration(a.min,a.max,a.flat)).unwrap_or(AxisCalibration{min:-1800,center:0,max:1800,deadzone:64,invert:false})
}
fn send(engine:&mut GestureEngine,sink:&mut UInputTouch)->io::Result<(usize,u64)>{
    let events=engine.drain();let count=events.len();let coalesced=engine.take_coalesced_moves();if count>0{sink.emit(&events)?;}Ok((count,coalesced))
}
fn run()->Result<(),Box<dyn std::error::Error>>{
    unsafe{libc::signal(libc::SIGINT,stop_signal as libc::sighandler_t);libc::signal(libc::SIGTERM,stop_signal as libc::sighandler_t);}
    let mut reader=EvdevReader::find_go_super()?;
    let name=reader.name().to_owned(); let path=reader.path().display().to_string();
    let (vendor,product)=reader.vendor_product();
    println!("[evdev] {name} {vendor:04x}:{product:04x} at {path}");
    let rx=axis_or_default(&reader,3); let ry=axis_or_default(&reader,4);
    let lx=axis_or_default(&reader,0); let ly=axis_or_default(&reader,1);
    let mut transform=ScreenTransform::r36s_default();
    transform.raw_x=rx; transform.raw_y=ry; transform.raw_y.invert=true;
    transform.origin_x=env_i32("DARKZ_TOUCH_ORIGIN_X",0);
    transform.origin_y=env_i32("DARKZ_TOUCH_ORIGIN_Y",0);
    transform.scale_x=env_f32("DARKZ_TOUCH_SCALE_X",1.0).clamp(0.1,3.0);
    transform.scale_y=env_f32("DARKZ_TOUCH_SCALE_Y",1.0).clamp(0.1,3.0);
    transform.swap_xy=env_bool("DARKZ_TOUCH_SWAP_XY",false);
    transform.raw_x.invert=env_bool("DARKZ_TOUCH_INVERT_X",false);
    transform.raw_y.invert=env_bool("DARKZ_TOUCH_INVERT_Y",true);
    transform.rotation=match env_i32("DARKZ_TOUCH_ROTATION",0){90=>darkz_apex_input::geometry::Rotation::Deg90,180=>darkz_apex_input::geometry::Rotation::Deg180,270=>darkz_apex_input::geometry::Rotation::Deg270,_=>darkz_apex_input::geometry::Rotation::Deg0};
    println!("[calibration] origin=({}, {}) scale=({}, {}) rotation={:?} swap_xy={}",transform.origin_x,transform.origin_y,transform.scale_x,transform.scale_y,transform.rotation,transform.swap_xy);
    let mut gestures=GestureEngine::new(transform);
    let mut touch=UInputTouch::create("/dev/uinput",SCREEN_WIDTH,SCREEN_HEIGHT,2)?;
    let mut keyboard=VirtualKeyboard::new();
    let keyboard_publisher=KeyboardPublisher::new()?;
    keyboard_publisher.publish(&keyboard)?;
    let mut keyboard_sink=UInputKeyboard::create("/dev/uinput")?;
    let mut metrics=Metrics::new();
    let mut primary=false; let mut secondary=false; let mut last_report=Instant::now();
    let mut last_rx=rx.center; let mut last_ry=ry.center;
    let mut last_lx=lx.center; let mut last_ly=ly.center;
    let mut dropped=false;
    let mut ignore_until_sync=false;
    println!("[runtime] Rust evdev -> gesture engine -> Type-B uinput, 640x480; shared evdev (no EVIOCGRAB)");
    println!("[mapping] B=touch; A=second contact while B held, otherwise touch; X/Y=double tap; R1=drag; L1=keyboard toggle");
    while RUNNING.load(Ordering::Relaxed){
        let mut pfd=libc::pollfd{fd:reader.as_raw_fd(),events:libc::POLLIN,revents:0};
        let _poll_start=Instant::now();
        let rc=unsafe{libc::poll(&mut pfd,1,2)};
        if rc<0{
            let err=io::Error::last_os_error();
            if err.kind()==io::ErrorKind::Interrupted{continue;} return Err(err.into());
        }
        if pfd.revents & (libc::POLLERR|libc::POLLHUP|libc::POLLNVAL) != 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof,"controller event node disconnected").into());
        }
        let events=reader.read_available()?;
        metrics.record_input(events.len());
        
        for EvdevEvent{event_type,code,value,..} in events.iter().copied(){
            if event_type==EV_SYN && code==SYN_DROPPED{
                gestures.release_all();primary=false;secondary=false;dropped=true;ignore_until_sync=true;continue;
            }
            if ignore_until_sync{
                if event_type==EV_SYN && code==0{ignore_until_sync=false;}
                continue;
            }
            if event_type==EV_ABS{
                match code{
                    3=>{last_rx=value;gestures.pointer_move(last_rx,last_ry)?;},
                    4=>{last_ry=value;gestures.pointer_move(last_rx,last_ry)?;},
                    0=>{last_lx=value;if secondary{let sx=lx.normalize(last_lx,SCREEN_WIDTH);let sy=ly.normalize(last_ly,SCREEN_HEIGHT);gestures.secondary_move_screen(sx as i32,sy as i32)?;}},
                    1=>{last_ly=value;if secondary{let sx=lx.normalize(last_lx,SCREEN_WIDTH);let sy=ly.normalize(last_ly,SCREEN_HEIGHT);gestures.secondary_move_screen(sx as i32,sy as i32)?;}},
                    _=>{}
                }
            }else if event_type==EV_KEY{
                if value==2{continue;}
                let pressed=value==1;
                if keyboard.is_visible(){
                    if pressed{
                        match code{
                            KEY_UP|BTN_DPAD_UP=>keyboard.move_cursor(0,-1),KEY_DOWN|BTN_DPAD_DOWN=>keyboard.move_cursor(0,1),
                            KEY_LEFT|BTN_DPAD_LEFT=>keyboard.move_cursor(-1,0),KEY_RIGHT|BTN_DPAD_RIGHT=>keyboard.move_cursor(1,0),
                            BTN_SOUTH=>{keyboard.activate_selected();if !keyboard.is_visible(){let n=keyboard_sink.type_text(keyboard.text())?;println!("[keyboard] injected {n} ASCII characters into focused app");}},KEY_BACKSPACE|BTN_SELECT=>keyboard.backspace(),
                            BTN_EAST|KEY_ESC|BTN_TL=>{keyboard.cancel();},
                            BTN_START|KEY_ENTER=>{let result=keyboard.submit();if let darkz_apex_input::keyboard::KeyboardResult::Submit(text)=result{let n=keyboard_sink.type_text(&text)?;println!("[keyboard] injected {n} ASCII characters into focused app");}},
                            
                            _=>{}
                        }
                    }
                    keyboard_publisher.publish(&keyboard)?;
                    continue;
                }
                match code{
                    BTN_SOUTH=>{gestures.button(GestureButton::Tap,pressed)?;primary=pressed;if !pressed{secondary=false;}},
                    BTN_EAST=>{
                        if pressed && primary {gestures.button(GestureButton::SecondaryContact,true)?;secondary=true;}
                        else if !pressed && secondary {gestures.button(GestureButton::SecondaryContact,false)?;secondary=false;}
                        else {gestures.button(GestureButton::Tap,pressed)?;}
                    },
                    BTN_NORTH|BTN_WEST=>gestures.button(GestureButton::DoubleTap,pressed)?,
                    BTN_TR=>gestures.button(GestureButton::HoldDrag,pressed)?,
                    BTN_TL if pressed=>{if keyboard.is_visible(){keyboard.close();}else{keyboard.open();}keyboard_publisher.publish(&keyboard)?;println!("[keyboard] visible={} (NextOS GLES overlay listens on /tmp/darkz-apex-keyboard.sock)",keyboard.is_visible());},
                    _=>{}
                }
            }
        }
        if dropped{
            eprintln!("[evdev] SYN_DROPPED: released all virtual contacts; verify controller state before continuing");
            dropped=false;
        }
        gestures.tick()?;
        let (emitted,coalesced)=send(&mut gestures,&mut touch)?;
        if emitted>0{
            let now_ms=monotonic_ms();
            let oldest=events.iter().map(|e|e.timestamp_ms).min().unwrap_or(now_ms);
            let age_ms=now_ms.saturating_sub(oldest).max(0) as u64;
            metrics.record_batch(emitted,Duration::from_millis(age_ms),coalesced);
        }
        if last_report.elapsed()>=Duration::from_secs(5){
            let m=metrics.snapshot();
            println!("[metrics] touch_events={} batches={} coalesced_moves={} max_batch={} avg_event_age={}ms max_event_age={}ms raw_input_rate={}ev/s",
                m.events,m.batches,m.coalesced_moves,m.max_batch,m.mean_latency_us/1000,m.max_latency_us/1000,m.input_events_per_second);
            last_report=Instant::now();
        }
        if rc==0 && emitted==0{thread::yield_now();}
    }
    gestures.release_all();let _=send(&mut gestures,&mut touch);keyboard.close();let _=keyboard_publisher.publish(&keyboard);
    println!("[runtime] stopped; virtual contacts released");
    Ok(())
}
fn capture(seconds:u64)->Result<(),Box<dyn std::error::Error>>{
    let mut reader=EvdevReader::find_go_super()?;
    println!("[capture] {} at {} for {}s",reader.name(),reader.path().display(),seconds);
    let end=Instant::now()+Duration::from_secs(seconds.clamp(1,120));
    while Instant::now()<end{
        let mut pfd=libc::pollfd{fd:reader.as_raw_fd(),events:libc::POLLIN,revents:0};
        let rc=unsafe{libc::poll(&mut pfd,1,50)};
        if rc<0{let e=io::Error::last_os_error();if e.kind()==io::ErrorKind::Interrupted{continue;}return Err(e.into());}
        if pfd.revents&(libc::POLLERR|libc::POLLHUP|libc::POLLNVAL)!=0{return Err(io::Error::new(io::ErrorKind::UnexpectedEof,"controller disconnected").into());}
        for e in reader.read_available()?{
            let kind=match e.event_type{EV_KEY=>"KEY",EV_ABS=>"ABS",EV_SYN=>"SYN",_=>"OTHER"};
            println!("{} code={} value={} t={}ms",kind,e.code,e.value,e.timestamp_ms);
        }
    }
    Ok(())
}
fn uinput_probe()->Result<(),Box<dyn std::error::Error>>{
    let sink=UInputTouch::create("/dev/uinput",SCREEN_WIDTH,SCREEN_HEIGHT,2)?;
    println!("[uinput] created and destroyed direct Type-B touchscreen without emitting any touch; kernel interface is available");
    drop(sink);Ok(())
}
fn uinput_self_test()->Result<(),Box<dyn std::error::Error>>{
    let mut sink=UInputTouch::create("/dev/uinput",SCREEN_WIDTH,SCREEN_HEIGHT,2)?;
    let mut engine=TouchEngine::new(SCREEN_WIDTH,SCREEN_HEIGHT,2)?;
    engine.down(0,320,240)?;
    let down=engine.drain();sink.emit(&down)?;
    engine.move_to(0,336,252)?;
    let moved=engine.drain();sink.emit(&moved)?;
    engine.up(0)?;
    let up=engine.drain();sink.emit(&up)?;
    println!("[uinput] created direct Type-B device and emitted {} lifecycle events in 3 SYN_REPORT batches; Unity reception is a separate hardware test",down.len()+moved.len()+up.len());
    Ok(())
}
fn main(){
    let args:Vec<String>=std::env::args().collect();
    if args.get(1).map(String::as_str)==Some("--capture"){
        let seconds=args.get(2).and_then(|v|v.parse().ok()).unwrap_or(10);
        if let Err(e)=capture(seconds){eprintln!("[capture] {e}");std::process::exit(2);}return;
    }
    if args.get(1).map(String::as_str)==Some("--uinput-probe"){
        if let Err(e)=uinput_probe(){eprintln!("[uinput-probe] {e}");std::process::exit(2);}return;
    }
    if args.get(1).map(String::as_str)==Some("--uinput-self-test"){
        if let Err(e)=uinput_self_test(){eprintln!("[uinput-test] {e}");std::process::exit(2);}return;
    }
    if args.iter().any(|a|a=="--probe"){
        match EvdevReader::find_go_super(){
            Ok(d)=>{
                println!("{} {:04x}:{:04x} {}",d.name(),d.vendor_product().0,d.vendor_product().1,d.path().display());
                match d.supported_codes(EV_KEY,0x2ff){Ok(v)=>println!("EV_KEY codes: {v:?}"),Err(e)=>eprintln!("EV_KEY query: {e}")};
                match d.supported_codes(EV_ABS,0x3f){Ok(v)=>println!("EV_ABS codes: {v:?}"),Err(e)=>eprintln!("EV_ABS query: {e}")};
                for code in [0u16,1,3,4] { if let Ok(a)=d.axis_info(code){println!("ABS_{code}: min={} max={} center~{} flat={} fuzz={}",a.min,a.max,(a.min+a.max)/2,a.flat,a.fuzz);} }
            },
            Err(e)=>{eprintln!("{e}");std::process::exit(2)}
        }
        return;
    }
    if let Err(e)=run(){eprintln!("[fatal] {e}");std::process::exit(1);}
}
