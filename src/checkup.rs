// A local report with no PC name, serials, process list, usernames or file paths.
use crate::{counters,preferences::Prefs,storage,system::{self,Result}};
use std::{time::{Instant,Duration},thread::sleep};

fn database(db:&rusqlite::Connection)->Result<String>{
    let check:String=db.query_row("PRAGMA quick_check(1)",[],|r|r.get(0))?;
    if check!="ok"{return Err("Database integrity check failed".into())}
    db.execute_batch("SAVEPOINT checkup")?;
    let result=db.execute("INSERT INTO history(category,recorded,summary) VALUES('diagnostics',unixepoch(),'write probe')",[]);
    db.execute_batch("ROLLBACK TO checkup; RELEASE checkup")?;
    result?;
    Ok("OK • integrity check and reversible write".into())
}
fn tool(name:&str)->&'static str{
    if std::env::var_os("ProgramFiles").is_some_and(|v|std::path::PathBuf::from(v).join(name).is_file()){"found"}else{"not found"}
}
pub fn report(game:bool)->Result<String>{
    let mut text=format!("SaTzCore {} • private Windows test\n",env!("CARGO_PKG_VERSION"));
    let initial=counters::read().0;
    let gpu=crate::gpu::Gpu::open();
    let os=system::powershell(include_str!("reports/checkup.ps1")).unwrap_or_else(|_|"Windows inventory unavailable".into());
    text+=&format!("\n{os}\n");
    sleep(Duration::from_millis(500));
    let (end,ram)=counters::read();
    let pct=|x:Option<f64>|x.map(|v|format!("{v:.1}%")).unwrap_or_else(||"unavailable".into());
    text+=&format!("\nCPU sample   {}     GPU sample   {}\n",pct(initial.zip(end).and_then(|(a,b)|satzcore::cpu(a,b))),pct(gpu.as_ref().and_then(|g|g.usage())));
    if let Some((used,total))=ram{text+=&format!("RAM   {:.1} / {:.1} GiB\n",used as f64/1073741824.,total as f64/1073741824.)}else{text+="RAM unavailable\n"}
    let journal=storage::journal().and_then(|db|db.query_row("SELECT count(*) FROM changes WHERE temporary=1 AND phase!='restored'",[],|r|r.get::<_,u32>(0)));
    text+=match journal{Ok(0)=>"No pending power recovery.\n",Ok(_)=>"Temporary change recorded. Check Recovery after switching Gaming Mode off.\n",Err(_)=>"Recovery journal unavailable. Avoid changes.\n"};
    let db=storage::open()?;
    if !game{
        text+=&format!("History   {}\n",database(&db).unwrap_or_else(|_|"Unable to verify local database".into()));
        for name in [r"Windows Defender\MpCmdRun.exe",r"ClamAV\clamscan.exe",r"YARA\yara64.exe",r"YARA\rules.yar"]{
            text+=&format!("{name}   {}\n",tool(name));
        }
        text+="File presence does not verify engine health. See Security → Scanner readiness.\n";
    }
    let p=Prefs::from_db(&db)?;
    let profile=p.get("profile");
    text+=&format!("\nProfile   {profile}   •   {:.0} FPS   •   {:.2} ms budget\nPower   {}   •   Recording   {}\n",p.target(),1000./p.target(),p.get("power"),p.get("record"));
    text+=match profile{
        "MuMu"=>"Check Android 15, 8 vCPUs, 12 GB, Vulkan and 1280 × 960 manually. Host presentations can include repeated frames.\n",
        "Valorant"=>"Check 1568 × 1080 manually. Keep the same refresh rate for each matched pair.\n",
        _=>"Use Gaming → Profile settings to select Valorant or MuMu before Save trial.\n"
    };
    let present=tool(r"PresentMon\PresentMon.exe");
    text+=&format!("PresentMon console   {present}\n");
    if present=="found"{text+="Verify capture permission with a short test. File presence alone cannot prove compatibility."}
    else{text+="Built-in frame capture requires the optional PresentMon console. You can still record system load and import CSV files."}
    text+="\nNo game settings changed. Review this report before sharing.";
    Ok(text)
}
pub fn overhead()->Result<String>{
    use sysinfo::{Pid,System,ProcessesToUpdate};
    let mut sys=System::new();
    sys.refresh_cpu_all();
    let cores=sys.cpus().len().max(1) as f64;
    let id=Pid::from_u32(std::process::id());
    let start=Instant::now();
    let mut readings=vec![];
    for i in 0..=10{
        crate::scanner::check()?;
        sys.refresh_cpu_all();
        sys.refresh_processes(ProcessesToUpdate::Some(&[id]),true);
        let p=sys.process(id).ok_or("Process counters unavailable")?;
        if i>0{readings.push((p.cpu_usage() as f64/cores,p.memory() as f64/1048576.))}
        if i<10{sleep(Duration::from_secs(1))}
    }
    let avg=readings.iter().map(|x|x.0).sum::<f64>()/readings.len() as f64;
    let peak=readings.iter().map(|x|x.1).fold(0.,f64::max);
    let result=format!("SaTzCore process only • {:.1} seconds\nMean CPU {:.2}% of {} logical processors\nPeak resident working set {:.1} MiB\nIncludes the measurement itself. Child processes and GPU use are excluded. Repeat minimized for comparison.",start.elapsed().as_secs_f64(),avg,cores,peak);
    storage::log("diagnostics",&result)?;
    Ok(result)
}
#[test] fn probe_leaves_history_untouched(){
    let db=rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("../schema.sql")).unwrap();
    database(&db).unwrap();
    assert_eq!(db.query_row("SELECT count(*) FROM history",[],|r|r.get::<_,usize>(0)).unwrap(),0);
}
