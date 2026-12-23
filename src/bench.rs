use crate::system::Result;
use std::{time::{Instant,Duration},net::{TcpStream,SocketAddr}};
pub fn latency()->Result<String>{
    let address:SocketAddr="1.1.1.1:443".parse()?;
    let mut samples=vec![];
    for _ in 0..8{
        let now=Instant::now();
        if TcpStream::connect_timeout(&address,Duration::from_millis(1500)).is_ok(){
            samples.push(now.elapsed().as_secs_f64()*1000.);
        }
    }
    if samples.len()<2{return Err("Insufficient successful TCP probes".into())}
    let jitter=samples.windows(2).map(|v|(v[0]-v[1]).abs()).sum::<f64>()/(samples.len()-1) as f64;
    Ok(format!("1.1.1.1:443   TCP connections\nAverage {:.2} ms\nMean consecutive difference {:.2} ms\n{} / 8 connection attempts failed\nThese figures measure a public endpoint, not a game server.",samples.iter().sum::<f64>()/samples.len() as f64,jitter,8-samples.len()))
}
pub fn cpu()->Result<String>{
    use sha2::{Sha256,Digest};
    let data=vec![37u8;1024*1024];
    let start=Instant::now();
    let mut n=0;
    while start.elapsed()<Duration::from_secs(2){
        std::hint::black_box(Sha256::digest(std::hint::black_box(&data)));
        n+=1;
    }
    let rate=n as f64/start.elapsed().as_secs_f64();
    let report=crate::insights::compare(&crate::storage::open()?,"Single-thread SHA-256","MiB/s",rate)?;
    crate::storage::log("benchmark",&report)?;
    Ok(report)
}
pub fn assistant(input:&str)->Result<String>{
    if input.trim().is_empty(){return Err("Type a question first. Requires a local Ollama server with llama3.2 installed.".into())}
    let body=serde_json::json!({"model":"llama3.2","stream":false,"keep_alive":0,"prompt":input,"system":"Give short Windows performance advice only. You cannot inspect the machine or run actions."}).to_string();
    let mut child=crate::system::command("curl.exe").args(["-q","--noproxy","*","--max-time","90","-sS","-H","Content-Type: application/json","--data-binary","@-","http://127.0.0.1:11434/api/generate"])
        .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn()?;
    use std::io::Write;
    child.stdin.take().unwrap().write_all(body.as_bytes())?;
    let out=child.wait_with_output()?;
    if !out.status.success(){return Err("Local Ollama unavailable. No cloud fallback.".into())}
    let response:serde_json::Value=serde_json::from_slice(&out.stdout)?;
    Ok(response["response"].as_str().or(response["error"].as_str()).unwrap_or("No answer").to_string())
}

pub fn memory()->Result<String>{
    let mut a=vec![0x51u8;32<<20];
    let mut b=vec![0u8;32<<20];
    b.copy_from_slice(&a);
    let time=Instant::now();
    for _ in 0..64{
        b.copy_from_slice(std::hint::black_box(&a));
        std::hint::black_box(&b);
        std::mem::swap(&mut a,&mut b);
    }
    let rate=2./time.elapsed().as_secs_f64();
    let result=crate::insights::compare(&crate::storage::open()?,"32 MiB × 64 cached copies","GiB/s",rate)?;
    crate::storage::log("benchmark",&result)?;
    Ok(result)
}

pub fn timed_capture(arg:&str,target:f64)->Result<String>{
    capture(arg,target,None)
}
pub fn capture(arg:&str,target:f64,save:Option<&std::path::Path>)->Result<String>{
    let pid=arg.trim().parse::<u32>().map_err(|_|"Enter the game or emulator renderer PID from Processes first.")?;
    if pid==0 || pid==std::process::id(){return Err("Choose the game process.".into())}
    let tool=std::path::PathBuf::from(std::env::var_os("ProgramFiles").ok_or("Program Files unavailable")?).join(r"PresentMon\PresentMon.exe");
    if !tool.is_file(){return Err("Install the official PresentMon console tool as Program Files / PresentMon / PresentMon.exe. You can also use CSV import.".into())}
    let identity=crate::process::identify(pid)?;
    let notice=save.map(|d|format!("\nAlso retain a private CSV at {}. It may contain application names and PIDs.",d.display())).unwrap_or_default();
    if !crate::confirm(&format!("Capture 60 seconds of host presentation times for PID {pid}?\n{}\nTarget {target} FPS. SaTzCore will wait for capture to finish. The summary is saved locally.{notice}",identity.0.display())){
        return Ok("Canceled".into())
    }
    if crate::process::identify(pid)?!=identity{return Err("Process changed. Capture canceled.".into())}
    let dir=crate::storage::directory();
    std::fs::create_dir_all(&dir)?;
    let capture=dir.join(format!("capture-{}-{}",pid,std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));
    std::fs::create_dir(&capture)?;
    let path=capture.join("frames.csv");
    use std::os::windows::process::CommandExt;
    let result=(||->Result<String>{
        let gpu=crate::gpu::Gpu::open();
        let mut samples:Vec<crate::storage::Sample>=vec![];
        let mut previous=crate::counters::read().0;
        let start=Instant::now();
        let mut next=1000;
        let mut child=std::process::Command::new(&tool).current_dir(crate::system::dir())
            .creation_flags(0x08000000).arg("--process_id").arg(pid.to_string())
            .args(["--timed","60","--terminate_after_timed","--v1_metrics","--no_console_stats","--output_file"])
            .arg(&path).spawn()?;
        loop{
            let elapsed=start.elapsed().as_millis() as u64;
            if elapsed>=next {
                let (ticks,memory)=crate::counters::read();
                let cpu=previous.zip(ticks).and_then(|(a,b)|satzcore::cpu(a,b));
                previous=ticks;
                samples.push((elapsed,cpu,gpu.as_ref().and_then(|g|g.usage()),memory.map(|m|m.0>>20)));
                next=(elapsed/1000+1)*1000;
            }
            if let Some(exit)=child.try_wait()?{
                if !exit.success(){return Err(format!("PresentMon failed ({exit}). Check session permissions and console tool version.").into())}
                break
            }
            if start.elapsed()>Duration::from_secs(85){
                child.kill()?;
                child.wait()?;
                return Err("Timed capture did not finish. No benchmark recorded.".into())
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        if crate::process::identify(pid)?!=identity{return Err("Process changed during capture. Discarding comparison.".into())}
        let mut result=crate::files::analyze(&path,target,&samples)?;
        if let Some(dest)=save {result+=&crate::trials::preserve(&path,dest,target)?;}
        let mut db=crate::storage::open()?;
        crate::storage::store_session(&mut db,&format!("Timed host capture • target {target} FPS • {} load samples",samples.len()),&samples)?;
        Ok(result)
    })();
    if result.is_ok(){
        let _=std::fs::remove_file(&path);
        let _=std::fs::remove_dir(&capture);
    }else if path.exists(){
        return Err(format!("{}\nReview incomplete capture at {}",result.unwrap_err(),path.display()).into())
    }
    result
}

#[cfg(test)] mod tests{
    #[test] fn invalid_target_is_rejected_before_launch(){
        assert!(super::timed_capture("0",400.).is_err());
        assert!(super::timed_capture("not a PID",120.).is_err());
    }
}

pub fn parallel()->Result<String>{
    use sha2::{Digest,Sha256};
    if !crate::confirm("Load available CPU threads for two seconds? Run outside games."){return Ok("Canceled".into())}
    let threads=std::thread::available_parallelism()?.get().min(64);
    let start=Instant::now();
    let workers=(0..threads).map(|_|std::thread::spawn(move||{
        let mut count=0u64;
        let data=vec![91u8;1<<20];
        while start.elapsed()<Duration::from_secs(2){
            std::hint::black_box(Sha256::digest(std::hint::black_box(&data))); count+=1;
        }
        count
    })).collect::<Vec<_>>();
    let mut total=0;
    for worker in workers{total+=worker.join().map_err(|_|"CPU worker failed")?;}
    let report=crate::insights::compare(&crate::storage::open()?,&format!("SHA-256 {threads} threads"),"MiB/s",total as f64/start.elapsed().as_secs_f64())?;
    crate::storage::log("benchmark",&report)?;
    Ok(report)
}

pub fn disk()->Result<String>{
    use std::io::{Read,Write,Seek};
    if !crate::confirm("Write, read and verify a new 64 MiB temporary test file in the SaTzCore data directory? This is a cached sequential test."){return Ok("Canceled".into())}
    let db=crate::storage::open()?;
    let path=crate::storage::directory().join(format!("bench-{}.tmp",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));
    use std::os::windows::fs::OpenOptionsExt;
    let mut f=std::fs::OpenOptions::new().read(true).write(true).custom_flags(0x04000000).create_new(true).open(path)?;
    let block=vec![172u8;1<<20];
    let mut buf=vec![0u8;1<<20];
    let start=Instant::now();
    for _ in 0..64{f.write_all(&block)?;}
    f.sync_all()?;
    let write=64./start.elapsed().as_secs_f64();
    f.rewind()?;
    let start=Instant::now();
    for _ in 0..64{f.read_exact(&mut buf)?;if block!=buf{return Err("Readback failed".into())}}
    let read=64./start.elapsed().as_secs_f64();
    drop(f);
    let output=format!("{}\n{}",crate::insights::compare(&db,"Cached write","MiB/s",write)?,crate::insights::compare(&db,"Cached read","MiB/s",read)?);
    crate::storage::log("benchmark",&output)?;
    Ok(output)
}

pub fn launch()->Result<String>{
    if !crate::confirm("Measure five launches of a Windows command that prints its own OS version? This measures process startup and command completion, not game loading."){return Ok("Canceled".into())}
    let mut values=Vec::new();
    for _ in 0..5{
        let start=Instant::now();
        crate::system::output("cmd.exe",&["/d","/c","ver"])?;
        values.push(start.elapsed().as_secs_f64()*1000.);
    }
    values.sort_by(f64::total_cmp);
    let result=format!("Command startup and completion • five runs\nMedian {:.2} ms   Range {:.2}–{:.2} ms",values[2],values[0],values[4]);
    crate::storage::log("benchmark",&result)?;
    Ok(result)
}
