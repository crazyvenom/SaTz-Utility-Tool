use crate::{files,system,process,bench,storage,confirm,system::Result};
use rfd::FileDialog;
pub const PAGES:&[(&str,&[&str])]=&[
    ("Maximum Gaming",&[]),
    ("Start Gaming Mode manually. Recording measures system load. Enter the renderer PID for a 60-second PresentMon capture or import a single-process CSV.",&["Capture Valorant","Capture MuMu","Import Valorant CSV","Import MuMu CSV","Session history","Power plans","Power options","Game settings","Graphics settings","CPU benchmark","Network test"]),
    ("Review normalized CPU load and memory use. Enter a PID to inspect it. Only supported desktop apps accept close requests.",&["CPU usage","RAM usage","Trim SaTzCore","Add to Boost","Protect PID","Review PID","Request close","Startup entries","Startup settings","Scheduled tasks","Services"]),
    ("Select a local file or folder. Scans are manual. Windows Security can act independently. No automatic file uploads.",&["Virus Scan","Multi-engine file","Scan folder","ClamAV file","ClamAV folder","File fingerprint","VirusTotal hash","File signature","YARA file","Defender status","Threat history","Windows Security"]),
    ("Review storage before cleanup. Temporary files are counted first. Use Windows Storage settings to remove selected items.",&["Clean Junk","Disk Cleanup","Storage settings","Largest files","Duplicate files","Drives","Drive health","Optimize drives","Software inventory","Store apps","Uninstall apps"]),
    ("Choose a report. Missing sensors are left unavailable.",&["System info","NVIDIA sensors","Drivers","Device problems","Windows Update","Drives","Drive health","Network","Network settings","Power plans"]),
    ("Compare benchmark history or review system errors. Local AI sends only your typed question to Ollama on this PC.",&["Boost My PC","CPU benchmark","Session history","Network test","Windows errors","App crashes","Restore points","Privacy controls","Local AI","Memory benchmark","Windows Update","Uninstall apps","Optimize drives"]),
    ("Settings are stored locally. Select an interval and enter days from 1 to 3650. Shortening a retention period expires old data on the next database open.",&["Storage policy","Session days","Benchmark days","Export settings","Import settings","Recovery","Check updates","Session history","Privacy controls","Startup settings"])
];
fn pick(folder:bool)->Result<std::path::PathBuf>{
    let p=if folder{FileDialog::new().pick_folder()}else{FileDialog::new().pick_file()};
    p.ok_or_else(||"Selection canceled".into())
}
pub fn run(name:&str,arg:&str)->Result<String>{
    match name{
        "Add to Boost"=>process::rule(arg,"review"),
        "Protect PID"=>process::rule(arg,"protect"),
        "Disk Cleanup"=>{system::command("cleanmgr.exe").spawn()?;Ok("Review categories and confirm cleanup in Windows Disk Cleanup.".into())},
        "CPU usage"=>process::list(false),
        "Trim SaTzCore"=>process::trim_self(),
        "RAM usage"|"Clean RAM"=>process::list(true),
        "Review PID"|"Request close"=>process::review(arg,name=="Request close"),
        "Virus Scan"|"Scan folder"|"ClamAV file"|"ClamAV folder"=>{
            let p=pick(name.ends_with("folder"))?;
            let engine=if name.starts_with("Clam"){ "ClamAV scan" }else{"Defender"};
            if !confirm(&format!("Run {engine} on {}? SaTzCore requests no remediation. Windows protection and sample submission policies remain independent.",p.display())){return Ok("Canceled".into())}
            files::scan(&p,engine)
        }
        "VirusTotal hash"=>{
            let p=pick(false)?;
            let hash=files::digest(&p)?;
            if confirm(&format!("Open VirusTotal in your browser? Only the SHA-256 fingerprint will be included in the URL.\n{hash}")){
                system::command("explorer.exe").arg(format!("https://www.virustotal.com/gui/file/{hash}")).spawn()?;
            }
            Ok(hash)
        }
        "File signature"=>files::signature(&pick(false)?),
        "YARA file"=>files::yara(&pick(false)?),
        "Multi-engine file"=>files::combined(&pick(false)?),
        "Memory benchmark"=>bench::memory(),
        "Check updates"=>system::updates(),
        "File fingerprint"=>files::inspect(&pick(false)?,false),
        "Largest files"|"Duplicate files"=>files::inspect(&pick(true)?,name=="Duplicate files"),
        "Clean Junk"=>files::junk(),
        "Boost My PC"=>process::boost(),
        "CPU benchmark"=>bench::cpu(),
        "Network test"=>if confirm("Make eight timed TCP connections to 1.1.1.1 on port 443?"){bench::latency()}else{Ok("Canceled".into())},
        "Local AI"=>bench::assistant(arg),
        "Capture Valorant"|"Capture MuMu"=>bench::timed_capture(arg,if name.ends_with("Valorant"){400.}else{120.}),
        "Import Valorant CSV"|"Import MuMu CSV"=>files::frames(&pick(false)?,if name.contains("Valorant"){400.}else{120.}),
        "Session history"=>Ok(storage::history()?),
        "Storage policy"=>Ok(format!("{}\nRetention in days\n{}",storage::directory().display(),storage::settings()?)),
        "Session days"|"Benchmark days"=>{
            let days=arg.trim().parse::<u32>()?;
            if confirm("Save the new retention period? Expired records will be removed on next access."){
                storage::update([((if name.starts_with("Session") {"session"} else {"benchmark"}).to_string(),days)].into())?;
            }
            storage::settings()
        }
        "Export settings"|"Save report"=>{
            let (file,content)=if name=="Save report"{("report.txt",arg.to_owned())}else{("retention.json",storage::settings()?)};
            let path=FileDialog::new().set_file_name(file).save_file().ok_or("Canceled")?;
            use std::io::Write;
            std::fs::OpenOptions::new().write(true).create_new(true).open(path)?.write_all(content.as_bytes())?;
            Ok("Saved locally.".into())
        }
        "Import settings"=>{
            let path=pick(false)?;
            if std::fs::metadata(&path)?.len()>4096{return Err("Settings file too large".into())}
            let entries=serde_json::from_slice(&std::fs::read(path)?)?;
            if confirm("Import retention settings? Expired records will be deleted on next access."){storage::update(entries)?}
            storage::settings()
        }
        _=>system::query(name)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn navigation_contract(){
        assert_eq!(super::PAGES.len(),8);
        for (i,(_,actions)) in super::PAGES.iter().enumerate().skip(1) {
            assert!(!actions.is_empty(),"Empty panel {i}");
            let mut seen=std::collections::HashSet::new();
            for action in *actions{assert!(seen.insert(action));}
        }
    }
    #[test]
    fn unknown_actions_are_rejected(){
        assert!(super::run("Unrecognized", "").is_err());
        assert!(super::run("Review PID", "invalid PID").is_err());
    }
}
