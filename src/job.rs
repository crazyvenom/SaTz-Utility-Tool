// Resource containment for local third-party scanner commands. This is not a
// restricted access token. Keep the host and engines unelevated.
use std::{ffi::c_void,os::windows::io::{AsRawHandle,FromRawHandle,OwnedHandle},process::Child};
use crate::system::Result;
#[repr(C)]
#[derive(Default)]
struct Basic {
    process_time:i64, job_time:i64, flags:u32, minimum:usize, maximum:usize,
    active:u32, affinity:usize, priority:u32, scheduling:u32
}
#[repr(C)]
#[derive(Default)]
struct Extended {
    basic:Basic, io:[u64;6], process_bytes:usize, job_bytes:usize,
    peak_process:usize, peak_job:usize
}
#[link(name="kernel32")]
extern "system"{
    fn CreateJobObjectW(attributes:*const c_void,name:*const u16)->*mut c_void;
    fn SetInformationJobObject(job:*mut c_void,class:u32,data:*const c_void,len:u32)->i32;
    fn AssignProcessToJobObject(job:*mut c_void,process:*mut c_void)->i32;
}
pub fn limits()->Result<OwnedHandle>{
    let raw=unsafe{CreateJobObjectW(std::ptr::null(),std::ptr::null())};
    if raw.is_null(){return Err(std::io::Error::last_os_error().into())}
    let handle=unsafe{OwnedHandle::from_raw_handle(raw)};
    let mut info=Extended::default();
    // KILL_ON_JOB_CLOSE | ACTIVE_PROCESS | PROCESS_MEMORY
    info.basic.flags=0x2000|0x8|0x100;
    info.basic.active=1;
    info.process_bytes=3usize<<30;
    if unsafe{SetInformationJobObject(raw,9,(&info as *const Extended).cast(),std::mem::size_of::<Extended>() as u32)}==0{
        return Err(std::io::Error::last_os_error().into())
    }
    Ok(handle)
}
pub fn bind(job:&OwnedHandle,child:&mut Child)->Result<()>{
    if unsafe{AssignProcessToJobObject(job.as_raw_handle(),child.as_raw_handle())}==0{
        let error=std::io::Error::last_os_error();
        let _=child.kill();
        let _=child.wait();
        return Err(format!("Scanner resource limits unavailable. No verdict. {error}").into())
    }
    Ok(())
}
#[test] fn worker_ends_on_drop(){
    assert_eq!(std::mem::size_of::<Extended>(),144);
    let job=limits().unwrap();
    let mut child=crate::system::command(r"WindowsPowerShell\v1.0\powershell.exe").args(["-NoProfile","-NonInteractive","-Command","Start-Sleep -Seconds 10"]).spawn().unwrap();
    bind(&job,&mut child).unwrap();
    drop(job);
    assert!(!child.wait().unwrap().success());
}
