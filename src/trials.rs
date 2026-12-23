// Pair captures by explicit filenames. No file paths, application names or PIDs
// are included in the report or stored in history.
use crate::{storage,system::Result};
use std::{fs::File,io::Read,path::Path};
pub const GUIDE:&str="Private trials • choose Valorant or MuMu in Profile settings. Warm up for five minutes. Use Save trial with the renderer PID and label (for example 1234 A1). Use one private folder per game. This requires PresentMon. Switch Gaming Mode off for A and on for B. Use A1.csv, A2.csv, A3.csv for your normal settings and B1.csv, B2.csv, B3.csv for Gaming Mode. Alternate order within successive pairs. Keep the same game build, driver, resolution, display refresh, recorder and route. Use one renderer and swap chain per CSV. Include Application, ProcessID, SwapChainAddress, TimeInSeconds and MsBetweenPresents. Record at least 30 seconds each. Select all six files with Trial results. Only aggregate results are saved locally. MuMu presentation intervals can include repeated frames. Compare similar hot drops separately.";

struct Run { app:String, seconds:f64, fps:f64, low:f64, tail:f64, late:f64 }
fn parse(reader:impl Read,target:f64)->Result<Run>{
    let mut csv=csv::Reader::from_reader(reader);
    let headers=csv.headers()?.clone();
    let column=|s:&str|headers.iter().position(|h|h.eq_ignore_ascii_case(s)).ok_or_else(||format!("Missing column {s}"));
    let (app,pid,chain,t,dt)=(column("Application")?,column("ProcessID")?,column("SwapChainAddress")?,column("TimeInSeconds")?,column("MsBetweenPresents")?);
    let mut identity=None;
    let mut start=None;
    let mut previous=None;
    let mut intervals=Vec::new();
    for row in csv.records(){
        let row=row?;
        let id=(&row[app],&row[pid],&row[chain]);
        if id.0.trim().is_empty() || id.1.parse::<u32>()?==0 || id.2.trim().is_empty(){return Err("Missing renderer identity".into())}
        let known=identity.get_or_insert_with(||(id.0.to_owned(),id.1.to_owned(),id.2.to_owned()));
        if (known.0.as_str(),known.1.as_str(),known.2.as_str())!=id{return Err("Mixed renderers".into())}
        let now=row[t].parse::<f64>()?;
        if !now.is_finite() || now<0. {return Err("Invalid timestamp".into())}
        start.get_or_insert(now);
        if let Some(last)=previous.replace(now){
            let ms=row[dt].parse::<f64>()?;
            let elapsed=(now-last)*1000.;
            if !ms.is_finite() || ms<=0. || elapsed<=0. || (elapsed-ms).abs()>0.25 {
                return Err("Missing or inconsistent presentation intervals".into())
            }
            if intervals.len()>=500000{return Err("Use shorter trial captures".into())}
            intervals.push(ms);
        }
    }
    let seconds=previous.ok_or("Empty trial")?-start.ok_or("Missing start")?;
    if seconds<30. || intervals.len()<1000{return Err("Each trial needs 30 seconds and 1,000 measured intervals".into())}
    let f=satzcore::summarize(&intervals,target).ok_or("Invalid measurements")?;
    intervals.sort_by(f64::total_cmp);
    Ok(Run{app:identity.unwrap().0,seconds,fps:f.fps,low:f.low_one.unwrap(),tail:intervals[(intervals.len()*99).div_ceil(100)-1],late:100.*f.over_budget as f64/intervals.len() as f64})
}
fn compare(runs:&[Run],target:f64)->Result<String>{
    if runs.len()!=6 || runs.iter().any(|r|!r.app.eq_ignore_ascii_case(&runs[0].app)){
        return Err("Use six captures from the same renderer application".into())
    }
    let mut report=format!("Private trials • {target} FPS target • B minus A\n");
    let mut changes=[[0.;3];4];
    for (i,pair) in runs.chunks_exact(2).enumerate(){
        let (a,b)=(&pair[0],&pair[1]);
        if (a.seconds-b.seconds).abs()>0.05*a.seconds.min(b.seconds){return Err("Pair durations differ by more than 5%".into())}
        report+=&format!("\nPair {}    {:.1}s / {:.1}s\nAverage FPS {:.1} → {:.1}    1% low {:.1} → {:.1}\np99 {:.2} → {:.2} ms    Over budget {:.1}% → {:.1}%\n",i+1,a.seconds,b.seconds,a.fps,b.fps,a.low,b.low,a.tail,b.tail,a.late,b.late);
        for (k,d) in [b.fps-a.fps,b.low-a.low,b.tail-a.tail,b.late-a.late].into_iter().enumerate(){changes[k][i]=d;}
    }
    report+="\nMedian paired change and range\n";
    for (values,label) in changes.iter_mut().zip(["Average FPS","1% low FPS","p99 ms","Over budget (percentage points)"]){
        values.sort_by(f64::total_cmp);
        report+=&format!("{label}   {:+.2}   [{:+.2}, {:+.2}]\n",values[1],values[0],values[2]);
    }
    report+=if changes[1][1]<0. || changes[2][1]>0.{"Frame consistency may have worsened. Restore the previous settings and repeat."}else{"Verify consistency in another set of matched runs."};
    report+="\nObserved host presentations only. Conditions, game identity and emulator guest FPS require independent verification.";
    Ok(report)
}
fn read(path:&Path,target:f64)->Result<Run>{
    let file=File::open(path)?;
    if file.metadata()?.len()>64<<20{return Err("Each trial CSV must be under 64 MiB".into())}
    parse(file.take(64<<20),target)
}
pub fn review()->Result<String>{
    let p=crate::preferences::Prefs::load()?;
    let profile=p.get("profile");
    if !matches!(profile,"Valorant"|"MuMu"){return Ok(GUIDE.into())}
    let files=rfd::FileDialog::new().set_title("Select A1, B1, A2, B2, A3 and B3").add_filter("PresentMon",&["csv"]).pick_files().ok_or("Canceled")?;
    if files.len()!=6{return Err(GUIDE.into())}
    let mut runs=Vec::new();
    let mut hashes=std::collections::HashSet::new();
    for name in ["A1.csv","B1.csv","A2.csv","B2.csv","A3.csv","B3.csv"]{
        let path=files.iter().find(|f|f.file_name().is_some_and(|n|n.eq_ignore_ascii_case(name))).ok_or(GUIDE)?;
        if std::fs::metadata(path)?.len()>64<<20{return Err("Trial exceeds 64 MiB".into())}
        if !hashes.insert(crate::files::digest(path)?){return Err("Duplicate trial input".into())}
        runs.push(read(path,p.target()).map_err(|e|format!("{name} • {e}"))?);
    }
    let report=compare(&runs,p.target())?;
    storage::log("benchmark",&report)?;
    Ok(report)
}
#[cfg(test)] mod tests{
    use super::*;
    fn sample(ms:u32)->String{
        let mut csv="Application,ProcessID,SwapChainAddress,TimeInSeconds,MsBetweenPresents\n".to_string();
        for i in 0..=31000/ms{csv+=&format!("test,3,x,{},{}\n",(i*ms) as f64/1000.,ms);}
        csv
    }
    #[test] fn save_without_overwrite(){
        let d=std::env::temp_dir().join(format!("trial-test-{}",std::process::id()));
        std::fs::create_dir(&d).unwrap();
        let src=d.join("frames.csv");
        let dst=d.join("A1.csv");
        let bytes=sample(4);
        std::fs::write(&src,&bytes).unwrap();
        preserve(&src,&dst,400.).unwrap();
        assert!(preserve(&src,&dst,400.).is_err());
        assert_eq!(std::fs::read_to_string(&dst).unwrap(),bytes);
        std::fs::remove_file(src).unwrap();
        std::fs::remove_file(dst).unwrap();
        std::fs::remove_dir(d).unwrap();
    }
    #[test] fn pairs(){
        let mut runs=[5,4,5,4,5,6].map(|ms|parse(sample(ms).as_bytes(),400.).unwrap());
        let report=compare(&runs,400.).unwrap();
        assert!(report.contains("Average FPS   +50.00"));
        runs[1].seconds=90.;
        assert!(compare(&runs,400.).is_err());
        runs[1].seconds=31.; runs[2].app="other".into();
        assert!(compare(&runs,400.).is_err());
    }
    #[test] fn gaps(){
        let csv=sample(5);
        for bad in ["test,3,x,0.001,5","other,3,x,0.005,5","test,3,x,0.005,NaN"]{
            assert!(parse(csv.replacen("test,3,x,0.005,5",bad,1).as_bytes(),120.).is_err());
        }
    }
}

fn trial_id(value:&str,gaming:bool)->Result<(&str,String)>{
    let fields=value.split_whitespace().collect::<Vec<_>>();
    if fields.len()!=2 || fields[0].parse::<u32>().unwrap_or(0)==0{
        return Err("Enter renderer PID and trial label, for example 1234 A1.".into())
    }
    let label=fields[1].to_ascii_uppercase();
    if !matches!(label.as_str(),"A1"|"A2"|"A3"|"B1"|"B2"|"B3"){
        return Err("Use A1, A2, A3, B1, B2 or B3".into())
    }
    if label.starts_with('B')!=gaming{return Err("Switch Gaming Mode off for A runs and on for B runs before capture.".into())}
    Ok((fields[0],label))
}
pub fn save(input:&str,gaming:bool)->Result<String>{
    let (pid,label)=trial_id(input,gaming)?;
    let p=crate::preferences::Prefs::load()?;
    if !matches!(p.get("profile"),"Valorant"|"MuMu"){return Ok(GUIDE.into())}
    let dir=rfd::FileDialog::new().set_title("Choose a private folder for this game's six trials").pick_folder().ok_or("Canceled")?;
    crate::scanner::local(&dir)?;
    let dest=dir.join(format!("{label}.csv"));
    if dest.try_exists()?{return Err("That trial is already saved. Choose another label or folder.".into())}
    crate::bench::capture(pid,p.target(),Some(&dest))
}
pub fn preserve(path:&Path,dest:&Path,target:f64)->Result<String>{
    use std::io::Write;
    let _=read(path,target)?;
    let bytes=std::fs::read(path)?;
    let mut f=File::create_new(dest)?;
    f.write_all(&bytes)?;
    f.sync_all()?;
    Ok(format!("\nSaved {}. Keep this trace private.",dest.display()))
}
#[test] fn names_and_modes(){
    assert!(trial_id("321 A1",false).is_ok());
    assert!(trial_id("321 B3",true).is_ok());
    for name in ["321 B1","321 ../A2","321 A4","0 A1","321 A1 &"]{assert!(trial_id(name,false).is_err())}
}
