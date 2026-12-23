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
    let db=crate::storage::open()?;
    for p in rows.iter().take(150){
        let class=if !supported(&p.name().to_string_lossy().to_ascii_lowercase()) || p.start_time()==0{"Protected"}
            else if let Some(path)=p.exe().and_then(|s|s.canonicalize().ok()){
                match policy(&db,&path)?.as_str(){"protect"=>"User protected","review"=>"Boost review","ask"=>"Optional",_=>"Unknown"}
            }else{"Unverified"};
        let io=p.disk_usage();
        text+=&format!("\nPID {:>6}    {:>5.1}%    {:>5} MiB    {:>6} KiB    {class}    {}",p.pid(),p.cpu_usage()/cores,p.memory()>>20,(io.read_bytes+io.written_bytes)>>10,p.name().to_string_lossy());
    }
    Ok(text)
}
struct Request{pid:u32,sent:bool,probe:bool}
unsafe extern "system" fn close_window(hwnd:HWND,arg:LPARAM)->BOOL {
    // EnumWindows calls synchronously with a pointer owned by the caller.
    let req=&mut *(arg as *mut Request);
    let mut pid=0;
    GetWindowThreadProcessId(hwnd,&mut pid);
    if pid==req.pid && IsWindowVisible(hwnd)!=0 {
        req.sent=req.probe || PostMessageW(hwnd,WM_CLOSE,0,0)!=0;
        return 0
    }
    1
}
pub fn identify(pid:u32)->Result<(PathBuf,u64)>{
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
    let rule=policy(&crate::storage::open()?,&identity.0)?;
    let permitted=supported(&name) && matches!(rule.as_str(),"ask"|"review") && identity.1!=0;
    let detail=format!("PID {pid}\n{}\nStarted at Unix time {}\n{}",identity.0.display(),identity.1,if permitted {"Eligible for a graceful window close."}else{"Protected from closure."});
    if !close{
        let signer=crate::files::signature(&identity.0).unwrap_or_else(|e|format!("Signature unavailable: {e}"));
        if identify(pid)?!=identity{return Err("Process changed during review".into())}
        return Ok(format!("{detail}\nRule   {rule}\n{signer}"))
    }
    if !permitted || identity.1==0 {return Err("Only supported desktop applications can be closed.".into())}
    if !crate::confirm(&format!("{detail}\nSave your work. Request closure of one visible window?")){return Ok("Canceled".into())}
    if policy(&crate::storage::open()?,&identity.0)?!=rule || identify(pid)?!=identity{return Err("Identity changed. Closure canceled.".into())}
    let mut request=Request{pid,sent:false,probe:false};
    unsafe{EnumWindows(Some(close_window),&mut request as *mut Request as isize);}
    Ok(if request.sent{"Close request sent. The application may still be running."}else{"No eligible visible window. Nothing was closed."}.into())
}

pub fn trim_self()->Result<String>{trim(true)}
pub fn trim(ask:bool)->Result<String>{
    #[link(name="kernel32")]
    extern "system" {
        fn GetCurrentProcess()->*mut std::ffi::c_void;
        fn SetProcessWorkingSetSize(handle:*mut std::ffi::c_void,min:usize,max:usize)->i32;
    }
    if ask && !crate::confirm("Trim only SaTzCore's own working set? Windows can reload these pages later. Other processes and the standby cache will not be touched."){return Ok("Canceled".into())}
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

fn supported(name:&str)->bool{
    matches!(name,"chrome.exe"|"msedge.exe"|"firefox.exe"|"discord.exe"|"spotify.exe"|"steam.exe"|"notepad.exe")
}
fn preference(path:&std::path::Path)->String{
    format!("close:{}",path.to_string_lossy().to_ascii_lowercase())
}

fn scope(db:&rusqlite::Connection)->Result<String>{
    let p=crate::preferences::Prefs::from_db(db)?;
    Ok(format!("close:profile:{}:",p.get("profile")))
}
fn set_rule(db:&mut rusqlite::Connection,path:&std::path::Path,mode:&str)->Result<()>{
    let tx=db.transaction()?;
    let global=preference(path);
    let local=format!("{}{}",scope(&tx)?,global);
    match mode{
        "protect"|"ask"=>{
            // Removing protection must never reactivate a previously approved close.
            for group in ["Maximum Gaming","Valorant","MuMu","Custom"]{
                tx.execute("DELETE FROM preferences WHERE name=?",[format!("close:profile:{group}:{global}")])?;
            }
            tx.execute("DELETE FROM preferences WHERE name=?",[&global])?;
            if mode=="protect"{tx.execute("INSERT INTO preferences VALUES(?,'protect')",[global])?;}
        }
        "review"=>{
            if policy(&tx,path)?=="protect"{return Err("Protected across all profiles. Use Reset app rule first.".into())}
            tx.execute("INSERT OR REPLACE INTO preferences VALUES(?,'review')",[local])?;
        }
        _=>return Err("Unsupported rule".into())
    }
    tx.commit()?;
    Ok(())
}
pub fn rule(input:&str,mode:&str)->Result<String>{
    let pid=input.trim().parse()?;
    let identity=identify(pid)?;
    if identity.1==0{return Err("Unverified process".into())}
    let name=identity.0.file_name().ok_or("No filename")?.to_string_lossy().to_ascii_lowercase();
    if mode=="review" && !supported(&name){return Err("This application cannot join a batch close plan.".into())}
    let mut db=crate::storage::open()?;
    let p=crate::preferences::Prefs::from_db(&db)?;
    let message=match mode{
        "review"=>format!("Offer in Boost review for {} only",p.get("profile")),
        "protect"=>"Protect in every profile and remove all Boost entries".into(),
        "ask"=>"Clear protection and Boost entries across every profile".into(),
        _=>return Err("Unknown rule".into())
    };
    if !crate::confirm(&format!("{message}?\n{}",identity.0.display())){return Ok("Canceled".into())}
    if identify(pid)?!=identity || crate::preferences::Prefs::from_db(&db)?.get("profile")!=p.get("profile"){
        return Err("Profile or process changed. Rule not saved.".into())
    }
    set_rule(&mut db,&identity.0,mode)?;
    Ok(format!("Saved • {message}\n{}",identity.0.display()))
}
fn policy(db:&rusqlite::Connection,path:&std::path::Path)->Result<String>{
    use rusqlite::OptionalExtension;
    let fetch=|key:&str|db.query_row("SELECT value FROM preferences WHERE name=?",[key],|r|r.get::<_,String>(0)).optional();
    let key=preference(path);
    match fetch(&key)?.as_deref(){
        Some("protect")=>return Ok("protect".into()),
        Some("review")|None=>{},
        _=>return Ok("protect".into())
    }
    match fetch(&format!("{}{}",scope(db)?,key))?.as_deref(){
        Some("review")=>Ok("review".into()),
        Some(_)=>Ok("protect".into()),
        None=>Ok("ask".into())
    }
}
pub fn profile_apps()->Result<String>{
    let db=crate::storage::open()?;
    let prefix=scope(&db)?;
    let mut q=db.prepare("SELECT name,value FROM preferences WHERE name LIKE 'close:%' ORDER BY name")?;
    let mut report=format!("{}\nUse Processes and enter a running PID to edit a rule. Protection applies across profiles. Older shared review lists require reapproval.\n",crate::preferences::Prefs::from_db(&db)?.get("profile"));
    for entry in q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))?{
        let (key,value)=entry?;
        if value=="protect"{report+=&format!("\nProtected   {}",&key[6..])}
        else if let Some(path)=key.strip_prefix(&prefix).and_then(|s|s.strip_prefix("close:")){
            report+=&format!("\nReview   {path}");
        }
    }
    Ok(report)
}
pub fn boost()->Result<String>{
    let db=crate::storage::open()?;
    let prefs=crate::preferences::Prefs::from_db(&db)?;
    if prefs.get("boost")=="Review only"{return Ok(format!("{}\n{}",crate::files::junk()?,list(false)?))}
    let mut sys=System::new();
    sys.refresh_processes(ProcessesToUpdate::All,true);
    let mut targets=Vec::new();
    let mut summary=String::new();
    for p in sys.processes().values(){
        if !supported(&p.name().to_string_lossy().to_ascii_lowercase()) || p.start_time()==0 {continue}
        let Some(path)=p.exe().and_then(|s|s.canonicalize().ok()) else{continue};
        if policy(&db,&path)?!="review"{continue}
        let pid=p.pid().as_u32();
        let mut probe=Request{pid,sent:false,probe:true};
        unsafe{EnumWindows(Some(close_window),&mut probe as *mut Request as isize);}
        if !probe.sent{continue}
        summary+=&format!("\nPID {pid}    {} MiB    {}",p.memory()>>20,path.display());
        targets.push((pid,(path,p.start_time())));
        if targets.len()>=10{break}
    }
    let mut count=0;
    let before=crate::counters::read().1;
    let mut message="No matching windows. Use Processes → Add to Boost with an eligible PID first.".to_string();
    if !targets.is_empty(){
        if !crate::confirm(&format!("Request one window close per listed process? Save your work. Closing windows cannot be undone.\n{summary}")){return Ok("Canceled. No close requests sent.".into())}
        for (pid,expected) in targets{
            if policy(&db,&expected.0)?!="review" || identify(pid).ok()!=Some(expected){continue}
            let mut req=Request{pid,sent:false,probe:false};
            unsafe{EnumWindows(Some(close_window),&mut req as *mut Request as isize);}
            if req.sent{count+=1}
        }
        message=format!("Sent {count} graceful close requests. Apps may still be running.");
        std::thread::sleep(Duration::from_secs(1));
    }
    if let (Some((a,_)),Some((b,_)))=(before,crate::counters::read().1){
        message+=&format!("\nSystem RAM used before / after: {} / {} MiB. Other activity also affects this change.",a>>20,b>>20);
    }
    if prefs.get("boost")=="Review apps + trim" || prefs.get("memory")=="Boost only" {message+=&format!("\n{}",trim_self()?);}
    crate::storage::log("optimization",&message)?;
    Ok(format!("{message}\n\n{}\n\n{}",crate::files::junk()?,list(false)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn protection_wins(){
        let mut db=rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../schema.sql")).unwrap();
        let path=std::path::Path::new("C:/Apps/Chrome.exe");
        db.execute("INSERT INTO preferences VALUES(?,'review')",[preference(path)]).unwrap();
        assert_eq!(policy(&db,path).unwrap(),"ask");
        set_rule(&mut db,path,"review").unwrap();
        assert_eq!(policy(&db,path).unwrap(),"review");
        db.execute("INSERT INTO preferences VALUES('profile','MuMu')",[]).unwrap();
        assert_eq!(policy(&db,path).unwrap(),"ask");
        set_rule(&mut db,path,"protect").unwrap();
        assert!(set_rule(&mut db,path,"review").is_err());
        db.execute("DELETE FROM preferences WHERE name='profile'",[]).unwrap();
        assert_eq!(policy(&db,path).unwrap(),"protect");
        set_rule(&mut db,path,"ask").unwrap();
        assert_eq!(policy(&db,path).unwrap(),"ask");
        for name in ["explorer.exe","svchost.exe","unknown.exe","valorant.exe","msmpeng.exe"]{assert!(!supported(name))}
    }
}

#[cfg(test)] mod windows_inventory {
    #[test]
    fn inspect_own_process_without_closing(){
        let pid=std::process::id().to_string();
        let detail=super::review(&pid,false).unwrap();
        assert!(detail.contains("Protected from closure"));
        assert!(super::review(&pid,true).is_err());
    }
}

pub fn own_memory()->String{
    let mut sys=System::new();
    let pid=Pid::from_u32(std::process::id());
    sys.refresh_processes(ProcessesToUpdate::Some(&[pid]),true);
    sys.process(pid).map(|p|format!("SaTzCore footprint   {:.1} MiB",p.memory() as f64/1048576.)).unwrap_or_else(||"Unavailable".into())
}

fn growth(values:&[u64])->Option<u64>{
    if values.len()!=6{return None}
    let delta=values[5].checked_sub(values[0])?;
    (delta>=16<<20 && values.windows(2).filter(|v|v[1]>v[0]).count()>=4).then_some(delta)
}
pub fn trends()->Result<String>{
    use std::collections::HashMap;
    let mut observed=HashMap::new();
    let mut system=System::new();
    let start=std::time::Instant::now();
    for i in 0..6{
        if i!=0{std::thread::sleep(Duration::from_secs(2))}
        system.refresh_processes(ProcessesToUpdate::All,true);
        for p in system.processes().values(){
            if p.start_time()==0{continue}
            let key=(p.pid().as_u32(),p.start_time(),p.name().to_string_lossy().into_owned());
            observed.entry(key).or_insert_with(Vec::new).push(p.memory());
        }
    }
    let mut rows=observed.iter().filter_map(|((pid,_,name),v)|Some((growth(v)?,pid,name,v[0],v[5]))).collect::<Vec<_>>();
    rows.sort_by_key(|r|std::cmp::Reverse(r.0));
    let mut result=format!("{} processes grew by at least 16 MiB with four or more increases over {:.1}s. Six samples required. This is a short working-set observation. Repeat under similar conditions before inferring a leak.\n",rows.len(),start.elapsed().as_secs_f64());
    for (delta,pid,name,a,b) in rows.into_iter().take(40){
        result+=&format!("\n{pid}   {name}    {} → {} MiB   (+{} MiB)",a>>20,b>>20,delta>>20);
    }
    Ok(result)
}
#[test] fn growth_rules(){
    let series=|v:[u64;6]|v.map(|n|n<<20);
    assert_eq!(growth(&series([1,6,10,15,17,25])),Some(24<<20));
    assert_eq!(growth(&series([1,1,1,1,1,200])),None);
    assert_eq!(growth(&series([30,29,28,27,26,25])),None);
    assert_eq!(growth(&[1,2]),None);
}
