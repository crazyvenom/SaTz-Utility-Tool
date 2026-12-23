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
    let report=format!("Single-thread SHA-256 throughput   {:.1} MiB/s\nCompare repeated runs under the same load.",n as f64/start.elapsed().as_secs_f64());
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
    let result=format!("32 MiB × 64 sequential copies    {:.2} GiB/s\nCached memory copy throughput. Compare under the same conditions.",2./time.elapsed().as_secs_f64());
    crate::storage::log("benchmark",&result)?;
    Ok(result)
}
