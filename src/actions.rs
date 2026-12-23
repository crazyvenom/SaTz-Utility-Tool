use crate::{maintenance,vault,preferences::Prefs,preferences,insights,files,system,process,bench,storage,confirm,system::Result};
use rfd::FileDialog;
pub const PAGES:&[(&str,&[&str])]=&[
    ("Maximum Gaming",&[]),
    ("Start Gaming Mode manually. Recording measures system load. Enter the renderer PID for a 60-second PresentMon capture or import a single-process CSV.",&["Game readiness","Capture Valorant","Profile settings","Private trials","Save trial","Trial results","Capture profile","Compare sessions","Export samples","Recording mode","Load insights","Capture MuMu","Import Valorant CSV","Import MuMu CSV","Session history","Power plans","Power options","Game settings","Graphics settings","CPU benchmark","Network test","Packet test","Compare DNS"]),
    ("Review normalized CPU load and memory use. Enter a PID from the table for Review, Scan, Protect or Close. Only supported desktop apps accept close requests.",&["CPU usage","GPU by process","Memory growth","Memory details","Scan PID","Memory mode","Memory threshold","Startup review","Boot history","Load insights","RAM usage","Trim SaTzCore","Add to Boost","Protect PID","Profile apps","Reset app rule","Review PID","Request close","Startup entries","Startup settings","Scheduled tasks","Services"]),
    ("Select a local file or folder. Quarantine supports top-level Downloads and Desktop files up to 64 MiB. Enter the ID from Recovery log to restore. Scans are manual. Windows Security can act independently. No automatic file uploads.",&["Virus Scan","Scanner readiness","Scanner exclusions","Exclude fingerprint","Remove exclusion","Startup files","Scan startup","Scan PID","Lookup privacy","Quarantine","Recovery log","Restore item","Multi-engine file","Scan folder","ClamAV file","ClamAV folder","File fingerprint","VirusTotal hash","File signature","YARA file","Defender status","Threat history","Windows Security"]),
    ("Clean Junk estimates files. Review cleanup moves selected old .tmp files into encrypted recovery. Enter up to 10 comma-separated WinGet IDs for individual approvals.",&["Clean Junk","Review cleanup","Review temp logs","Review crash dumps","Recovery log","Restore cleanup","Storage map","Storage treemap","Debloat review","App dependencies","Software updates","Upgrade by ID","Uninstall by ID","Exclude update","Allow update","Update exclusions","Disk Cleanup","Storage settings","Largest files","Duplicate files","Drives","Drive health","Optimize drives","Software inventory","Store apps","Uninstall apps"]),
    ("Choose a report. Missing sensors are left unavailable.",&["PC test","Overhead test","System info","Network activity","Network rates","App traffic","Driver candidates","Driver backup","Driver rollback","Load insights","Self usage","NVIDIA sensors","Drivers","Device problems","Windows Update","Drives","Drive health","Network","Network settings","Power plans"]),
    ("Compare benchmark history or review system errors. Local AI sends only your typed question to Ollama on this PC.",&["Boost My PC","Boost settings","Multi-core CPU","Storage benchmark","Verify Windows","Repair Windows","Restore point","Privacy review","Software updates","Upgrade by ID","Uninstall by ID","CPU benchmark","Session history","Network test","Windows errors","App crashes","Crash patterns","Restore points","Privacy controls","Offline advice","Local AI","App launch test","Memory benchmark","Windows Update","Uninstall apps","Optimize drives"]),
    ("Select a setting to cycle values. Use Recovery log to find IDs. Select an interval and enter days from 1 to 3650. Shortening a retention period expires old data on the next database open.",&["Storage policy","Clear history","Maintenance","Reminders","Profile settings","Target FPS","Power behavior","Recording mode","Boost settings","Memory mode","Memory threshold","Polling interval","Show charts","Quick actions","Lookup privacy","Privacy presets","Recovery log","Restore item","Restore cleanup","Reduce menu motion","Undo menu motion","Reduce window motion","Undo window motion","Session days","Benchmark days","Sensor days","Diagnostic days","Scan days","Optimization days","Export settings","Import settings","Recovery","Check updates","Session history","Privacy controls","Startup settings"])
];
fn pick(folder:bool)->Result<std::path::PathBuf>{
    let p=if folder{FileDialog::new().pick_folder()}else{FileDialog::new().pick_file()};
    p.ok_or_else(||"Selection canceled".into())
}
pub fn run(name:&str,arg:&str)->Result<String>{
    match name{
        "Game readiness"|"PC test"=>crate::checkup::report(name=="Game readiness"),
        "Overhead test"=>crate::checkup::overhead(),
        "Storage treemap"=>Err("Choose a folder in Cleanup".into()),
        "Profile apps"=>process::profile_apps(),
        "Reset app rule"=>process::rule(arg,"ask"),
        "Private trials"=>Ok(crate::trials::GUIDE.into()),
        "Save trial"=>Err("Use Save trial in Gaming".into()),
        "Driver candidates"=>if confirm("Query your configured Windows Update service for applicable driver metadata? No drivers will be installed."){system::powershell(include_str!("reports/drivers.ps1"))}else{Ok("Canceled".into())},
        "App dependencies"=>system::powershell(include_str!("reports/dependencies.ps1")),
        "Network rates"=>system::powershell(include_str!("reports/rates.ps1")),
        "App traffic"=>{system::command("resmon.exe").spawn()?;Ok("Open Network in Resource Monitor. Sort Processes with Network Activity by Total (B/sec).".into())},
        "Crash patterns"=>system::powershell(include_str!("reports/crashes.ps1")),
        "Privacy presets"=>preferences::privacy(),
        "Offline advice"=>crate::insights::advice(),
        "App launch test"=>bench::launch(),
        "Scanner exclusions"|"Exclude fingerprint"|"Remove exclusion"=>crate::scanner::exclusions(name,arg),
        "Trial results"=>crate::trials::review(),
        "Memory growth"=>process::trends(),
        "Clear history"=>storage::clear(arg),
        "Startup files"=>crate::scanner::startup(None),
        "Scan startup"=>crate::scanner::startup(Some(arg)),
        "Scanner readiness"=>crate::scanner::readiness(),
        "Reduce menu motion"|"Undo menu motion"|"Reduce window motion"|"Undo window motion"=>crate::tweaks::run(name),
        "Profile settings"=>Prefs::cycle("profile"),
        "Recording mode"=>Prefs::cycle("record"),
        "Memory mode"=>Prefs::cycle("memory"),
        "Memory threshold"=>Prefs::cycle("threshold"),
        "Boost settings"=>Prefs::cycle("boost"),
        "Target FPS"=>Prefs::cycle("target"),
        "Polling interval"=>Prefs::cycle("poll"),
        "Power behavior"=>Prefs::cycle("power"),
        "Quick actions"=>Prefs::cycle("shortcuts"),
        "Show charts"=>Prefs::cycle("charts"),
        "Lookup privacy"=>Prefs::cycle("privacy"),
        "Reminders"=>Prefs::cycle("reminders"),
        "Maintenance"=>{
            let tasks=preferences::due(&storage::open()?)?;
            Ok(if tasks.is_empty(){"No maintenance reminders due.".into()}else{tasks.join("\n")})
        }
        "Export samples"=>storage::export_samples(),
        "Compare sessions"=>insights::recent(),
        "Load insights"=>Err("Open the live dashboard to read observations".into()),
        "Capture profile"=>bench::timed_capture(arg,Prefs::load()?.target()),
        "Storage map"=>maintenance::map(&pick(true)?),
        "Self usage"=>process::review(&std::process::id().to_string(),false).map(|s|format!("{}\n{}",s,process::own_memory())),
        "Multi-core CPU"=>bench::parallel(),
        "Storage benchmark"=>bench::disk(),
        "Quarantine"=>vault::move_selected("quarantine"),
        "Review temp logs"=>vault::move_selected("temp-log"),
        "Review crash dumps"=>vault::move_selected("crash-dump"),
        "Review cleanup"=>vault::move_selected("cleanup"),
        "Recovery log"=>vault::list(),
        "Restore item"=>vault::restore(arg,"quarantine"),
        "Restore cleanup"=>vault::restore(arg,"cleanup"),
        "Scan PID"=>{
            let pid=arg.trim().parse()?;
            let target=process::identify(pid)?;
            if target.1==0{return Err("Process identity unavailable.".into())}
            if process::identify(pid)?!=target{return Err("Stale process.".into())}
            files::combined(&target.0)
        },
        "Upgrade by ID"|"Uninstall by ID"=>maintenance::batch(arg,name=="Uninstall by ID"),
        "Exclude update"|"Allow update"|"Update exclusions"=>maintenance::exclusions(name,arg),
        "Network activity"|"Startup review"|"Boot history"|"Driver backup"|"Driver rollback"|
        "Verify Windows"|"Repair Windows"|"Privacy review"|"Restore point"|"Software updates"|"Debloat review"=>maintenance::run(name),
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
            let mut report=files::scan(&p,engine)?;
            if p.is_file() && Prefs::load()?.get("privacy")=="Hash on scan"{report+=&files::reputation(&p)?;}
            storage::log("scan",&format!("Manual scan via {engine}. See the live report for coverage."))?;
            Ok(report)
        }
        "VirusTotal hash"=>files::reputation(&pick(false)?),
        "File signature"=>files::signature(&pick(false)?),
        "YARA file"=>files::yara(&pick(false)?),
        "Multi-engine file"=>files::combined(&pick(false)?),
        "Memory benchmark"=>bench::memory(),
        "Check updates"=>system::updates(),
        "File fingerprint"=>files::inspect(&pick(false)?,false),
        "Largest files"|"Duplicate files"=>files::inspect(&pick(true)?,name=="Duplicate files"),
        "Clean Junk"=>vault::summary(),
        "Boost My PC"=>process::boost(),
        "CPU benchmark"=>bench::cpu(),
        "Network test"=>if confirm("Make eight timed TCP connections to 1.1.1.1 on port 443?"){bench::latency()}else{Ok("Canceled".into())},
        "Local AI"=>bench::assistant(arg),
        "Capture Valorant"|"Capture MuMu"=>bench::timed_capture(arg,if name.ends_with("Valorant"){400.}else{120.}),
        "Import Valorant CSV"|"Import MuMu CSV"=>files::frames(&pick(false)?,if name.contains("Valorant"){400.}else{120.}),
        "Session history"=>Ok(storage::history()?),
        "Storage policy"=>Ok(format!("{}\n{}\nRetention in days\n{}",storage::directory().display(),Prefs::load()?.show(),storage::settings()?)),
        "Session days"|"Benchmark days"|"Sensor days"|"Diagnostic days"|"Scan days"|"Optimization days"=>{
            let days=arg.trim().parse::<u32>()?;
            if confirm("Save the new retention period? Expired records will be removed on next access."){
                storage::update([((match name{"Session days"=>"session","Benchmark days"=>"benchmark","Sensor days"=>"sensors","Diagnostic days"=>"diagnostics","Scan days"=>"scan",_=>"optimization"}).to_string(),days)].into())?;
            }
            storage::settings()
        }
        "Export settings"|"Save report"=>{
            let (file,content)=if name=="Save report"{("report.txt",arg.to_owned())}else{("SaTzCore-settings.json",preferences::export()?)};
            let path=FileDialog::new().set_file_name(file).save_file().ok_or("Canceled")?;
            use std::io::Write;
            std::fs::OpenOptions::new().write(true).create_new(true).open(path)?.write_all(content.as_bytes())?;
            Ok("Saved locally.".into())
        }
        "Import settings"=>{
            let path=pick(false)?;
            if std::fs::metadata(&path)?.len()>4096{return Err("Settings file too large".into())}
            let entries=serde_json::from_slice(&std::fs::read(path)?)?;
            if confirm("Import profile and retention settings? Expired records will be deleted on next access."){preferences::import(&mut storage::open()?,entries)?}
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
