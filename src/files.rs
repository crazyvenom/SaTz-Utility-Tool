use crate::system::Result;
use std::{path::{Path,PathBuf},fs::{self,File},io::{Read,BufReader},collections::HashMap,os::windows::fs::MetadataExt,time::Duration};
use sha2::{Sha256,Digest};
use walkdir::WalkDir;

fn regular(m:&fs::Metadata)->bool {m.file_attributes() & 0x400==0}
pub fn digest(path:&Path)->Result<String>{
    let mut file=BufReader::new(File::open(path)?);
    let mut sha=Sha256::new();
    std::io::copy(&mut file,&mut sha)?;
    Ok(format!("{:x}",sha.finalize()))
}
pub fn inspect(path:&Path,duplicates:bool)->Result<String>{
    if !regular(&fs::symlink_metadata(path)?) {return Err("Link targets are excluded".into())}
    if path.is_file(){
        let m=fs::metadata(path)?;
        return Ok(format!("{}\n{} bytes\nSHA-256\n{}\n\nA fingerprint identifies a file. Use Virus Scan to check for threats.",path.display(),m.len(),digest(path)?))
    }
    let mut items=Vec::new();
    let mut skipped=0;
    let mut bytes=0u64;
    let mut limited=false;
    for entry in WalkDir::new(path).max_depth(40).follow_links(false).into_iter()
        .filter_entry(|e|fs::symlink_metadata(e.path()).is_ok_and(|m|regular(&m))) {
        let Ok(entry)=entry else{skipped+=1;continue};
        if !entry.file_type().is_file(){continue}
        let Ok(meta)=entry.metadata() else{skipped+=1;continue};
        bytes+=meta.len();
        items.push((meta.len(),entry.into_path()));
        if items.len()>=50000{limited=true;break}
    }
    let mut report=format!("{} files    {:.2} GiB    {} read errors\nDepth limit 40. Links excluded. File limit reached: {}\n",items.len(),bytes as f64/1073741824.,skipped,limited);
    items.sort_by(|a,b|b.0.cmp(&a.0));
    if !duplicates {
        for (size,p) in items.iter().take(100) {report+=&format!("\n{:>9.1} MiB   {}",*size as f64/1048576.,p.display())}
        return Ok(report)
    }
    report.push_str("\nPossible matches by size and SHA-256. Hard links may share storage.\n");
    let mut hashes=HashMap::new();
    let mut budget=4u64<<30;
    let mut count=0;
    for (i,(n,p)) in items.iter().enumerate(){
        if *n==0 || (i==0 || items[i-1].0!=*n) && items.get(i+1).map(|x|x.0)!=Some(*n){continue}
        if *n>budget {skipped+=1;continue}
        budget-=*n;
        if let Ok(hash)=digest(p){
            if let Some(first)=hashes.insert(hash,p){
                count+=1;
                if count<=100{report+=&format!("\n{}\n{}\n",first.display(),p.display())}
            }
        }else{skipped+=1}
    }
    Ok(format!("{report}\n{count} candidate pairs. {skipped} errors or files outside the 4 GiB hashing budget."))
}

pub fn scan(path:&Path,engine:&str)->Result<String>{
    crate::scanner::local(path)?;
    if engine=="Defender" && crate::preferences::Prefs::load()?.get("privacy")=="Local only"{
        return Err("Local only skips Defender because Windows may submit samples. Use ClamAV or YARA.".into())
    }
    let folder=PathBuf::from(std::env::var_os("ProgramFiles").ok_or("Program Files unavailable")?);
    if !path.is_absolute() || !regular(&fs::symlink_metadata(path)?) {return Err("Select a local file or directory".into())}
    let (exe,args)=match engine {
        "ClamAV scan"=>(folder.join(r"ClamAV\clamscan.exe"),vec!["--recursive","--infected","--max-files=1000","--max-recursion=12","--max-filesize=128M","--max-scansize=256M","--alert-exceeds-max=yes","--follow-dir-symlinks=0","--follow-file-symlinks=0"]),
        _=>(folder.join(r"Windows Defender\MpCmdRun.exe"),vec!["-Scan","-ScanType","3","-DisableRemediation","-File"])
    };
    if !exe.is_file(){return Err(format!("Engine unavailable at {}. No scan ran.",exe.display()).into())}
    let out=crate::scanner::run(std::process::Command::new(&exe).current_dir(crate::system::dir()).args(args).arg(path)
        .creation_flags(0x08000000),300)?;
    let text=match (engine,out.status.code()){
        (_,Some(0))=>"Engine reported no outstanding detection. Check the coverage below.",
        ("ClamAV scan",Some(1))=>"ClamAV alert. Review the name and any scan limit warnings.",
        ("ClamAV scan",_)=>"ClamAV scan incomplete. Check definitions and permissions.",
        (_,Some(2))=>"Possible detection or incomplete scan. Review the engine report.",
        _=>"Scan inconclusive. Check Windows Security and engine availability."
    };
    let detail=format!("{}\n{}\n{}\n{}\n{}",path.display(),text,out.status,String::from_utf8_lossy(&out.stdout),String::from_utf8_lossy(&out.stderr));
    if !completed(engine,out.status.code()){return Err(detail.into())}
    Ok(detail)
}
fn completed(engine:&str,code:Option<i32>)->bool{
    code==Some(0) || (engine=="ClamAV scan" && code==Some(1))
}
#[test] fn scanner_errors_are_inconclusive(){
    assert!(completed("ClamAV scan",Some(1)));
    assert!(completed("Defender",Some(0)));
    for engine in ["ClamAV scan","Defender"]{
        assert!(!completed(engine,None));
        assert!(!completed(engine,Some(2)));
    }
}
use std::os::windows::process::CommandExt;

pub fn junk()->Result<String>{
    let dir=std::env::temp_dir();
    let mut bytes=0;
    let mut count=0;
    let mut sample=String::new();
    for file in fs::read_dir(&dir)?.flatten(){
        let Ok(m)=file.metadata() else{continue};
        if regular(&m) && m.is_file() && file.path().extension().is_some_and(|v|v.eq_ignore_ascii_case("tmp"))
            && m.modified()?.elapsed().unwrap_or_default() > Duration::from_secs(604800){
            count+=1;
            bytes+=m.len();
            if count<=50{sample+=&format!("\n{}",file.file_name().to_string_lossy())}
        }
    }
    Ok(format!("{count} top-level .tmp files older than 7 days in {}.\nEstimated {:.2} MiB. Nothing deleted. Review Windows Storage settings for cleanup.\n{sample}",dir.display(),bytes as f64/1048576.))
}

pub fn frames(path:&Path,target:f64)->Result<String>{analyze(path,target,&[])}
pub fn analyze(path:&Path,target:f64,samples:&[crate::storage::Sample])->Result<String>{
    if fs::metadata(path)?.len()>128<<20 {return Err("Capture exceeds the 128 MiB analysis limit. Split it before importing.".into())}
    let mut csv=csv::Reader::from_reader(File::open(path)?.take(128<<20));
    let headers=csv.headers()?.clone();
    let col=headers.iter().position(|h|matches!(h.trim_start_matches('\u{feff}'),"MsBetweenPresents"|"msBetweenPresents"|"FrameTime"|"FrameTimeMs")).ok_or("Need a PresentMon frame-time column in ms")?;
    let time=headers.iter().position(|h|h=="TimeInSeconds");
    let mut timeline=crate::timeline::Timeline::default();
    let mut ms=vec![];
    let mut rejected=0;
    let mut source=None;
    for row in csv.records(){
        let row=row?;
        let id:Vec<_>=headers.iter().zip(row.iter()).filter(|(h,_)|matches!(*h,"ProcessID"|"Application"|"SwapChainAddress")).map(|(_,v)|v.to_owned()).collect();
        if source.get_or_insert(id.clone())!=&id {return Err("Filter the capture to one application, process and swap chain.".into())}
        if let Some(n)=row.get(col).and_then(|s|s.parse::<f64>().ok()).filter(|n|n.is_finite() && *n>0.){
            if !samples.is_empty(){timeline.add(time.and_then(|i|row.get(i)),n,target)}
            if ms.len()>=2_000_000{return Err("Split captures larger than two million intervals.".into())}
            ms.push(n)
        }else{rejected+=1}
    }
    let f=satzcore::summarize(&ms,target).ok_or("No usable intervals")?;
    ms.sort_by(f64::total_cmp);
    let low=|n:Option<f64>|n.map(|v|format!("{v:.1}")).unwrap_or_else(||"Insufficient samples".into());
    let mut report=format!("Target {target} FPS    •    {} intervals    •    {rejected} skipped\nAverage {:.1} FPS\n1% low {} FPS\n0.1% low {} FPS\np99 frame time {:.2} ms\nOver budget {:.1}%\nHost presentation intervals may include repeated emulator frames.",ms.len(),f.fps,low(f.low_one),low(f.low_point_one),ms[(ms.len()*99).div_ceil(100)-1],100.*f.over_budget as f64/ms.len() as f64);
    if !samples.is_empty(){report+=&timeline.report(samples)}
    if rejected==0{
        let db=crate::storage::open()?;
        report+=&format!("\n\n{}",crate::insights::compare(&db,&format!("Target {target}"),"FPS",f.fps)?);
        if let Some(low)=f.low_one{report+=&format!("\n{}",crate::insights::compare(&db,&format!("Target {target}"),"1% low",low)?);}
    }else{report+="\nIncomplete capture. Excluded from baselines."}
    crate::storage::log("benchmark",&report)?;
    Ok(report)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn known_fingerprint(){
        let path=std::env::temp_dir().join(format!("satz-hash-{}",std::process::id()));
        fs::write(&path,b"abc").unwrap();
        assert_eq!(digest(&path).unwrap(),"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        fs::remove_file(path).unwrap();
    }
    #[test] fn reject_merged_capture(){
        let path=std::env::temp_dir().join(format!("satz-frames-{}",std::process::id()));
        fs::write(&path,b"ProcessID,FrameTime\n1,5\n2,4\n").unwrap();
        assert!(frames(&path,400.).unwrap_err().to_string().contains("one application"));
        fs::remove_file(path).unwrap();
    }
}

pub fn signature(path:&Path)->Result<String>{
    crate::scanner::local(path)?;
    if crate::preferences::Prefs::load()?.get("privacy")=="Local only"{return Err("Online certificate checks skipped.".into())}
    let out=crate::scanner::run(crate::system::command(r"WindowsPowerShell\v1.0\powershell.exe")
        .env("SATZ_FILE",path)
        .args(["-NoProfile","-NonInteractive","-Command",r#"$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.Encoding]::UTF8;Get-AuthenticodeSignature -LiteralPath $env:SATZ_FILE | Select Status,StatusMessage,@{Name='Publisher';Expression={$_.SignerCertificate.Subject}} | Format-List"#]),30)?;
    if !out.status.success(){return Err("Signature check unavailable".into())}
    Ok(format!("{}\n{}\nA valid signature alone does not establish file safety.",path.display(),String::from_utf8_lossy(&out.stdout)))
}

pub fn yara(path:&Path)->Result<String>{
    crate::scanner::local(path)?;
    let base=PathBuf::from(std::env::var_os("ProgramFiles").ok_or("Program Files unavailable")?).join("YARA");
    let exe=base.join("yara64.exe");
    let rules=base.join("rules.yar");
    if !exe.is_file() || !rules.is_file(){return Err(format!("Requires yara64.exe and trusted rules.yar in {}. No scan ran.",base.display()).into())}

    let out=crate::scanner::run(std::process::Command::new(exe).current_dir(&base).creation_flags(0x08000000)
        .args(["-a","60"]).arg(rules).arg(path),75)?;
    if !out.status.success(){return Err(format!("Rules scan failed: {}",String::from_utf8_lossy(&out.stderr)).into())}
    Ok(if out.stdout.is_empty(){"No matching rules in the selected rule set. Coverage is limited.".into()}
        else{format!("Review matching rules\n{}",String::from_utf8_lossy(&out.stdout))})
}

fn scan_hash(path:&Path)->Result<String>{
    let mut source=File::open(path)?;
    let mut buf=vec![0;65536];
    let mut hash=Sha256::new();
    loop{
        crate::scanner::check()?;
        let n=source.read(&mut buf)?;
        if n==0{break}
        hash.update(&buf[..n]);
    }
    Ok(format!("{hash:x}",hash=hash.finalize()))
}
pub fn combined(path:&Path)->Result<String>{
    crate::scanner::local(path)?;
    if !path.is_file() || !regular(&fs::symlink_metadata(path)?) {return Err("Select a regular file".into())}
    if !crate::confirm(&format!("Analyze {} with installed Defender, ClamAV and YARA? No automatic uploads by SaTzCore. Windows protection and sample policies apply. Engines may be unavailable.",path.display())){
        return Ok("Canceled".into())
    }
    let hash=scan_hash(path)?;
    if crate::scanner::skipped(&hash)?{return Ok("Excluded by fingerprint. No scan ran. Safety unknown.".into())}
    let mut report=format!("{}\nSHA-256   {hash}\nReview each engine separately. Missing results do not establish safety.",path.display());
    let mut completed=0;
    for (name,test) in [("Defender",0),("ClamAV",1),("YARA",2),("Authenticode",3)]{
        crate::scanner::check()?;
        if scan_hash(path)?!=hash{return Err("Selected file changed. Discard this report and rescan.".into())}
        let result=match test {
            0=>scan(path,"Defender"),
            1=>scan(path,"ClamAV scan"),
            2=>yara(path),
            _ if crate::preferences::Prefs::load()?.get("privacy")=="Local only"=>Err("Online certificate checks skipped.".into()),
            _=>signature(path)
        };
        report+=&format!("\n\n━━ {name}\n");
        match result {
            Ok(detail)=>{if test<3{completed+=1} report+=&detail},
            Err(e)=>report+=&format!("Unavailable or incomplete: {e}")
        }
    }
    crate::scanner::check()?;
    if scan_hash(path)?!=hash{return Err("File changed while scanning. Discard this report.".into())}
    if completed==0 {report.push_str("\n\nInconclusive. No scanner returned a result.")}
    if crate::preferences::Prefs::load()?.get("privacy")=="Hash on scan"{report+=&reputation(path)?;}
    crate::storage::log("scan",&format!("Manual scan   {completed} of 3 engines returned reports. Results require review."))?;
    Ok(report)
}

#[cfg(test)]
mod audit_tests{
    #[test]
    fn folder_inventory_and_duplicates(){
        let dir=std::env::temp_dir().join(format!("satzcore-dups-{}",std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        for name in ["a","b"]{std::fs::write(dir.join(name),b"same").unwrap()}
        assert!(super::inspect(&dir,true).unwrap().contains("1 candidate pairs"));
        assert!(super::inspect(&dir,false).unwrap().contains("2 files"));
        for name in ["a","b"]{std::fs::remove_file(dir.join(name)).unwrap()}
        std::fs::remove_dir(dir).unwrap();
    }
}

pub fn reputation(path:&Path)->Result<String>{
    crate::scanner::local(path)?;
    let prefs=crate::preferences::Prefs::load()?;
    if prefs.get("privacy")=="Local only"{return Ok("Local-only mode. No fingerprint shared.".into())}
    let hash=scan_hash(path)?;
    crate::scanner::check()?;
    if prefs.get("privacy")=="Hash on scan" || crate::confirm(&format!("Share this fingerprint in a VirusTotal browser lookup? The file remains local.\n{hash}")){
        crate::system::command("explorer.exe").arg(format!("https://www.virustotal.com/gui/file/{hash}")).spawn()?;
        return Ok(format!("\nVirusTotal requested for {hash}. Review findings in the browser."))
    }
    Ok("Lookup canceled".into())
}
