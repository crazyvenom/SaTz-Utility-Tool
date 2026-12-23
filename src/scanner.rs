use crate::system::Result;
use std::{io::Read,process::{Command,Output,Stdio},sync::atomic::{AtomicBool,Ordering},time::{Duration,Instant}};

static CANCEL:AtomicBool=AtomicBool::new(false);
pub fn reset(){CANCEL.store(false,Ordering::Release)}
pub fn cancel(){CANCEL.store(true,Ordering::Release)}
pub fn check()->Result<()>{
    if CANCEL.load(Ordering::Acquire){return Err("Scan stopped. Results incomplete. Windows protection may continue independently.".into())}
    Ok(())
}
pub fn task(name:&str)->bool{
    matches!(name,"Virus Scan"|"Scan PID"|"Multi-engine file"|"Scan folder"|"ClamAV file"|"ClamAV folder"|"YARA file"|"File signature")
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
    let mut child=cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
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
