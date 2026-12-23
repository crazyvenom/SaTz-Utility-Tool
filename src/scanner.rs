use crate::system::Result;
use std::{io::Read,process::{Command,Output,Stdio},sync::atomic::{AtomicBool,Ordering},time::{Duration,Instant}};

static CANCEL:AtomicBool=AtomicBool::new(false);
pub fn reset(){CANCEL.store(false,Ordering::Release)}
pub fn cancel(){CANCEL.store(true,Ordering::Release)}
pub fn check()->Result<()>{
    if CANCEL.load(Ordering::Acquire){return Err("Task stopped. Results incomplete. Windows protection may continue independently.".into())}
    Ok(())
}
pub fn task(name:&str)->bool{
    matches!(name,"Storage treemap"|"Storage map"|"Overhead test"|"Scan startup"|"Virus Scan"|"Scan PID"|"Multi-engine file"|"Scan folder"|"ClamAV file"|"ClamAV folder"|"YARA file"|"File signature")
}
fn drain(mut pipe:impl Read)->std::io::Result<(Vec<u8>,bool)>{
    let mut data=Vec::new();
    let mut chunk=[0u8;8192];
    let mut truncated=false;
    loop{
        let n=pipe.read(&mut chunk)?;
        if n==0{break}
        let keep=n.min(8192-data.len());
        data.extend_from_slice(&chunk[..keep]);
        truncated|=keep<n;
    }
    Ok((data,truncated))
}
pub fn run(cmd:&mut Command,seconds:u64)->Result<Output>{
    check()?;
    let name=std::path::Path::new(cmd.get_program()).file_name().and_then(|n|n.to_str()).unwrap_or("");
    let limits=if matches!(name,"clamscan.exe"|"yara64.exe"){Some(crate::job::limits()?)}else{None};
    let mut child=cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    if let Some(job)=&limits{crate::job::bind(job,&mut child)?;}
    let out=child.stdout.take().unwrap();
    let err=child.stderr.take().unwrap();
    let stdout=std::thread::spawn(move||drain(out));
    let stderr=std::thread::spawn(move||drain(err));
    let start=Instant::now();
    let status=loop{
        if check().is_err() || start.elapsed()>=Duration::from_secs(seconds){
            let _=child.kill();
            let _=child.wait();
            check()?;
            return Err(format!("Scanner time limit ({seconds}s) reached. Incomplete. Windows protection may continue independently.").into())
        }
        if let Some(status)=child.try_wait()?{break status}
        std::thread::sleep(Duration::from_millis(100));
    };
    while !stdout.is_finished() || !stderr.is_finished(){
        check()?;
        if start.elapsed()>=Duration::from_secs(seconds){return Err("Incomplete engine output".into())}
        std::thread::sleep(Duration::from_millis(20));
    }
    let (stdout,a)=stdout.join().map_err(|_|"Cannot read engine output")??;
    let (stderr,b)=stderr.join().map_err(|_|"Cannot read engine errors")??;
    if a||b{return Err(format!("Incomplete report. Output exceeded 8 KiB per stream. Review engine history.\n{}\n{}",String::from_utf8_lossy(&stdout),String::from_utf8_lossy(&stderr)).into())}
    Ok(Output{status,stdout,stderr})
}
pub fn readiness()->Result<String>{
    let base=std::path::PathBuf::from(std::env::var_os("ProgramFiles").ok_or("No Program Files directory")?);
    let mut report=String::from("Manual scans only. Presence does not verify definitions or engine health.\n");
    for path in [r"Windows Defender\MpCmdRun.exe",r"ClamAV\clamscan.exe",r"YARA\yara64.exe",r"YARA\rules.yar"]{
        let status=match base.join(path).metadata(){
            Ok(m) if m.is_file()=>m.modified().ok().and_then(|t|t.elapsed().ok()).map(|d|format!("present • file modified {} days ago",d.as_secs()/86400)).unwrap_or_else(||"present • age unknown".into()),
            _=>"missing or inaccessible".into()
        };
        report+=&format!("\n{path}   {status}");
    }
    report+="\n\nDefender status\n";
    report+=&crate::system::query("Defender status").unwrap_or_else(|e|format!("Unavailable • {e}"));
    report+="\nClamAV database and YARA coverage require separate verification.";
    Ok(report)
}
#[cfg(test)] mod tests{
    #[test] fn bounded(){
        let bytes=vec![42;100000];
        let (v,cut)=super::drain(&bytes[..]).unwrap();
        assert!(cut && v.len()==8192);
    }
    #[test] fn deadlines(){
        let mut cmd=crate::system::command("whoami.exe");
        super::cancel();
        assert!(super::run(&mut cmd,3).unwrap_err().to_string().contains("stopped"));
        super::reset();
        assert!(super::run(&mut cmd,0).unwrap_err().to_string().contains("limit"));
        assert!(super::run(&mut cmd,10).unwrap().status.success());
    }
}

use std::{path::{Path,PathBuf,Prefix,Component},os::windows::fs::MetadataExt,sync::Mutex};
static STARTUP:Mutex<Vec<PathBuf>>=Mutex::new(Vec::new());

pub fn local(path:&Path)->Result<()>{
    let mut parts=path.components();
    let Some(Component::Prefix(p))=parts.next() else{return Err("Choose an absolute local path".into())};
    let letter=match p.kind(){
        Prefix::Disk(d)|Prefix::VerbatimDisk(d)=>d,
        _=>return Err("Network and device paths excluded".into())
    };
    if parts.next()!=Some(Component::RootDir) || parts.any(|c|!matches!(c,Component::Normal(n) if !n.to_string_lossy().contains(':'))){
        return Err("Ambiguous file path".into())
    }
    let root=[letter as u16,58,92,0];
    #[link(name="kernel32")]
    extern "system"{fn GetDriveTypeW(root:*const u16)->u32;}
    if !matches!(unsafe{GetDriveTypeW(root.as_ptr())},2|3){return Err("Choose local fixed or removable storage.".into())}
    for part in path.ancestors().collect::<Vec<_>>().into_iter().rev(){
        let m=std::fs::symlink_metadata(part)?;
        if m.file_attributes() & (0x400|0x1000)!=0{return Err("Links and offline files excluded".into())}
    }
    Ok(())
}

pub fn startup(arg:Option<&str>)->Result<String>{
    if let Some(id)=arg{
        let number=id.trim().parse::<usize>().map_err(|_|"Enter a number from Startup files.")?;
        let path=STARTUP.lock().unwrap().get(number.wrapping_sub(1)).cloned().ok_or("Run Startup files and select a listed number.")?;
        local(&path)?;
        return crate::files::combined(&path)
    }
    STARTUP.lock().unwrap().clear();
    let json=crate::system::powershell(r#"
        $paths=@(Get-CimInstance Win32_StartupCommand | ForEach-Object {
            $raw=[Environment]::ExpandEnvironmentVariables([string]$_.Command)
            if($raw -match '^\s*"([A-Za-z]:\\[^"]+?\.exe)"(?:\s|$)' -or $raw -match '^\s*([A-Za-z]:\\[^\s"]+?\.exe)(?:\s|$)'){$matches[1]}
        } | Sort-Object -Unique)
        ConvertTo-Json -InputObject $paths -Compress
    "#)?;
    let mut paths:Vec<PathBuf>=serde_json::from_str(&json)?;
    paths.retain(|p|local(p).is_ok() && p.is_file() && p.extension().is_some_and(|x|x.eq_ignore_ascii_case("exe")));
    let mut report=format!("{} accessible startup executables. Entries with ambiguous paths and scripts are excluded. Enter a number and choose Scan startup to review that file only. Arguments and dependencies are outside this scan.\n",paths.len());
    for (i,path) in paths.iter().enumerate(){report+=&format!("\n{}   {}",i+1,path.display())}
    *STARTUP.lock().unwrap()=paths;
    Ok(report)
}
#[test] fn file_scope(){
    assert!(local(&crate::system::dir().join("whoami.exe")).is_ok());
    for path in [r"\\server\files\a",r"\\.\pipe\foo",r"C:\foo:stream",r"C:foo",r"..\foo"]{
        assert!(local(Path::new(path)).is_err())
    }
}

fn fingerprint(s:&str)->Result<String>{
    let key=s.trim().to_ascii_lowercase();
    if key.len()!=64 || !key.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Paste one full SHA-256 fingerprint.".into())}
    Ok(key)
}
pub fn exclusions(name:&str,arg:&str)->Result<String>{
    let db=crate::storage::journal()?;
    if name!="Scanner exclusions"{
        let key=fingerprint(arg)?;
        if !crate::confirm(&format!("{name} for {key}? Applies to manual SaTzCore multi-engine file and process reviews only. Single-engine scans and Windows Security remain unchanged.")){return Ok("Canceled".into())}
        let sql=if name=="Exclude fingerprint"{"INSERT OR IGNORE INTO ignored_scan_hashes VALUES(?1,unixepoch())"}else{"DELETE FROM ignored_scan_hashes WHERE digest=?1"};
        db.execute(sql,[key])?;
    }
    let mut q=db.prepare("SELECT digest FROM ignored_scan_hashes ORDER BY created DESC")?;
    let entries=q.query_map([],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(format!("{} manual multi-engine exclusions. Paste SHA-256 to add or remove. A changed file has a different fingerprint.\n{}",entries.len(),entries.join("\n")))
}
pub fn skipped(hash:&str)->Result<bool>{
    let db=crate::storage::journal()?;
    let exists:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM ignored_scan_hashes WHERE digest=?)",[fingerprint(hash)?],|r|r.get(0))?;
    Ok(exists && !crate::confirm("You excluded this fingerprint. Override the exclusion for this scan only?"))
}
#[test] fn exact_fingerprints(){
    assert!(fingerprint(&"Z".repeat(64)).is_err());
    assert!(fingerprint("*").is_err());
    assert_eq!(fingerprint(&"B".repeat(64)).unwrap(),"b".repeat(64));
}
