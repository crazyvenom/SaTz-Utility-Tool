use crate::system::Result;
use sysinfo::{System,ProcessesToUpdate,Pid};
use std::{time::Duration,path::PathBuf};
use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows,GetWindowThreadProcessId,IsWindowVisible,PostMessageW,WM_CLOSE};
use windows_sys::Win32::Foundation::{HWND,LPARAM,BOOL};
pub fn list(by_memory:bool)->Result<String>{
    let mut s=System::new();
    s.refresh_cpu_all();
    s.refresh_processes(ProcessesToUpdate::All,true);
    std::thread::sleep(Duration::from_millis(850));
    s.refresh_cpu_all();
    s.refresh_processes(ProcessesToUpdate::All,true);
    let cores=s.cpus().len().max(1) as f32;
    let mut rows=s.processes().values().collect::<Vec<_>>();
    rows.sort_by(|a,b| if by_memory{b.memory().cmp(&a.memory())}else{b.cpu_usage().total_cmp(&a.cpu_usage())});
    let mut text=format!("{} processes • enter a PID to review a desktop app\nCPU is normalized to {} logical processors. Disk = read + write delta.\n",rows.len(),cores);
    if let Some((used,total))=crate::counters::read().1{
        let ratio=used as f64/total as f64;
        text+=&format!("Physical memory {:.1}% in use. {}\n",ratio*100.,if ratio>0.85{"Review large apps before closing. Usage alone does not prove pressure."}else{"No blanket memory purge recommended."});
    }
    for p in rows.iter().take(150){
        let io=p.disk_usage();
        text+=&format!("\nPID {:>6}    {:>5.1}%    {:>5} MiB    {:>6} KiB    {}",p.pid(),p.cpu_usage()/cores,p.memory()>>20,(io.read_bytes+io.written_bytes)>>10,p.name().to_string_lossy());
    }
    Ok(text)
}
struct Request{pid:u32,sent:bool}
unsafe extern "system" fn close_window(hwnd:HWND,arg:LPARAM)->BOOL {
    // EnumWindows calls synchronously with a pointer owned by the caller.
    let req=&mut *(arg as *mut Request);
    let mut pid=0;
    GetWindowThreadProcessId(hwnd,&mut pid);
    if pid==req.pid && IsWindowVisible(hwnd)!=0 {
        req.sent=PostMessageW(hwnd,WM_CLOSE,0,0)!=0;
        return 0
    }
    1
}
fn identify(pid:u32)->Result<(PathBuf,u64)>{
    let id=Pid::from_u32(pid);
    let mut s=System::new();
    s.refresh_processes(ProcessesToUpdate::Some(&[id]),true);
    let p=s.process(id).ok_or("Process unavailable")?;
    Ok((p.exe().ok_or("Path unavailable")?.canonicalize()?,p.start_time()))
}
pub fn review(input:&str,close:bool)->Result<String>{
    let pid=input.trim().parse::<u32>()?;
    let identity=identify(pid)?;
    let name=identity.0.file_name().ok_or("No filename")?.to_string_lossy().to_ascii_lowercase();
    let permitted=matches!(name.as_str(),"chrome.exe"|"msedge.exe"|"firefox.exe"|"discord.exe"|"spotify.exe"|"steam.exe"|"notepad.exe");
    let detail=format!("PID {pid}\n{}\nStarted at Unix time {}\n{}",identity.0.display(),identity.1,if permitted {"Eligible for a graceful window close."}else{"Protected from closure."});
    if !close{return Ok(detail)}
    if !permitted || identity.1==0 {return Err("Only supported desktop applications can be closed.".into())}
    if !crate::confirm(&format!("{detail}\nSave your work. Request closure of one visible window?")){return Ok("Canceled".into())}
    if identify(pid)?!=identity{return Err("Identity changed. Closure canceled.".into())}
    let mut request=Request{pid,sent:false};
    unsafe{EnumWindows(Some(close_window),&mut request as *mut Request as isize);}
    Ok(if request.sent{"Close request sent. The application may still be running."}else{"No eligible visible window. Nothing was closed."}.into())
}

pub fn trim_self()->Result<String>{
    #[link(name="kernel32")]
    extern "system" {
        fn GetCurrentProcess()->*mut std::ffi::c_void;
        fn SetProcessWorkingSetSize(handle:*mut std::ffi::c_void,min:usize,max:usize)->i32;
    }
    if !crate::confirm("Trim only SaTzCore's own working set? Windows can reload these pages later. Other processes and the standby cache will not be touched."){return Ok("Canceled".into())}
    let current=Pid::from_u32(std::process::id());
    let mut system=System::new();
    let mut used=||{
        system.refresh_processes(ProcessesToUpdate::Some(&[current]),true);
        system.process(current).map(|p|p.memory()>>20)
    };
    let before=used();
    // The current-process pseudo handle cannot point to a game or third-party process.
    if unsafe{SetProcessWorkingSetSize(GetCurrentProcess(),usize::MAX,usize::MAX)}==0{
        return Err(std::io::Error::last_os_error().into())
    }
    let after=used();
    match (before,after){
        (Some(a),Some(b))=>Ok(format!("SaTzCore working set\nBefore   {a} MiB\nAfter   {b} MiB\nThis is a temporary change. No other process was trimmed.")),
        _=>Ok("Windows accepted the request. Counters unavailable.".into())
    }
}
