use crate::{preferences::Prefs,storage,system::Result};
use std::{collections::VecDeque,time::Instant};

#[derive(Default)]
pub struct Monitor{
    pub samples:VecDeque<(f64,f64,f64)>,
    consecutive:usize,
    last_trim:Option<Instant>,
}
impl Monitor{
 pub fn observe(&mut self,cpu:Option<f64>,gpu:Option<f64>,memory:Option<(u64,u64)>,p:&Prefs,gaming:bool)->bool{
    let (used,total)=memory.unwrap_or_default();
    let load=if total>0 {100.*used as f64/total as f64}else{-1.};
    if self.samples.len()==600{self.samples.pop_front();}
    self.samples.push_back((cpu.unwrap_or(-1.),gpu.unwrap_or(-1.),load));
    let threshold=p.get("threshold").parse::<f64>().unwrap_or(85.);
    let pressure=match p.get("memory"){
        "Threshold"=>load>=threshold,
        "Pressure"=>load>=90. && total.saturating_sub(used)<2*1024*1024*1024,
        _=>false
    };
    self.consecutive=if pressure && !gaming {self.consecutive+1}else{0};
    if self.consecutive>=10 && self.last_trim.is_none_or(|t|t.elapsed().as_secs()>300){
        self.last_trim=Some(Instant::now());
        self.consecutive=0;
        return true
    }
    false
 }
 pub fn report(&self)->String{
    let mut out=format!("Last {} samples in this session\n",self.samples.len());
    for (i,name) in ["CPU","GPU","Memory"].iter().enumerate(){
        let mut values=self.samples.iter().map(|s|[s.0,s.1,s.2][i]).filter(|n|*n>=0.).collect::<Vec<_>>();
        if values.is_empty(){out+=&format!("\n{name} unavailable");continue}
        let latest=*values.last().unwrap();
        values.sort_by(f64::total_cmp);
        let median=values[values.len()/2];
        let peak=*values.last().unwrap();
        out+=&format!("\n{name}    median {median:.1}%    peak {peak:.1}%    latest {latest:.1}%");
        if latest>=90. || latest>median+30.{
            out+=match i{
                0=>"\nReview CPU usage and per-core load before closing approved apps.",
                1=>"\nTest one lower rendering setting and compare frame-time tails.",
                _=>"\nReview sustained growth in the RAM table. Do not clear game memory."
            };
        }
    }
    out+="\n\nThese are observations of system load. A brief spike alone cannot establish the cause of a frame drop.";
    out
 }
}
pub fn compare(db:&rusqlite::Connection,kind:&str,measure:&str,value:f64)->Result<String>{
    if !value.is_finite() || value<0.{return Err("Invalid result".into())}
    let tag=format!("metric|{kind}|{measure}|");
    let mut q=db.prepare("SELECT summary FROM history WHERE category='benchmark' AND instr(summary,?1)=1 ORDER BY id DESC LIMIT 9")?;
    let mut samples=q.query_map([&tag],|r|r.get::<_,String>(0))?.filter_map(|row|row.ok()?.strip_prefix(&tag)?.parse::<f64>().ok()).filter(|n|n.is_finite() && *n>0.).collect::<Vec<_>>();
    let old=samples.first().copied();
    samples.sort_by(f64::total_cmp);
    let result=if let Some(previous)=old {
        let median=samples[samples.len()/2];
        let delta=(value/median-1.)*100.;
        let flag=if delta < -5. {"Possible regression. Repeat the same workload and review recent changes."}else{"Use matched runs before attributing gains."};
        format!("{kind}  {measure}   {value:.2}\nPrevious {previous:.2}    Median {median:.2} over {} runs    {delta:+.1}%\n{flag}",samples.len())
    }else{format!("{kind}  {measure}   {value:.2}   First recorded baseline")};
    db.execute("INSERT INTO history(category,recorded,summary) VALUES('benchmark',unixepoch(),?1)",[format!("{tag}{value}")])?;
    Ok(result)
}
pub fn recent()->Result<String>{
    let db=storage::open()?;
    let mut q=db.prepare("SELECT datetime(recorded,'unixepoch','localtime'),summary FROM history WHERE category IN ('session','benchmark') AND summary NOT LIKE 'metric|%' ORDER BY id DESC LIMIT 10")?;
    let rows=q.query_map([],|r|Ok(format!("{}\n{}",r.get::<_,String>(0)?,r.get::<_,String>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(if rows.is_empty(){"Record a session or run a benchmark to establish a baseline.".into()}else{rows.join("\n\n")})
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn pressure_requires_sustained_samples_and_no_gaming(){
    let mut m=Monitor::default(); let p=Prefs::default();
    for _ in 0..20{assert!(!m.observe(None,None,Some((98,100)),&p,true));}
    for _ in 0..9{assert!(!m.observe(None,None,Some((98,100)),&p,false));}
    assert!(m.observe(None,None,Some((98,100)),&p,false));
    assert!(!m.observe(None,None,Some((98,100)),&p,false));
 }
 #[test] fn segregate_fps_targets(){
    let db=rusqlite::Connection::open_in_memory().unwrap();db.execute_batch(include_str!("../schema.sql")).unwrap();
    assert!(compare(&db,"400","FPS",320.).unwrap().contains("baseline"));
    assert!(compare(&db,"120","FPS",112.).unwrap().contains("baseline"));
    assert!(compare(&db,"400","FPS",250.).unwrap().contains("regression"));
 }
}

fn suggest(cpu:f64,gpu:Option<f64>,memory:f64)->String{
    let mut advice=Vec::new();
    if cpu>=85.{advice.push("CPU load stayed high. Compare the top CPU applications during a matched run. Review optional apps before closing any.")}
    if gpu.is_some_and(|v|v>=95.){advice.push("GPU load stayed near capacity. Change one rendering setting and compare 1% lows at the same resolution.")}
    if memory>=85.{advice.push("RAM usage stayed high. Check Memory details and Memory growth outside the game. A high percentage alone does not establish pressure.")}
    if advice.is_empty(){advice.push("No sustained resource threshold crossed. Inspect the slowest presentation intervals and per-core activity. Brief stalls can escape one-second sampling.")}
    advice.join("\n")
}
pub fn advice()->Result<String>{
    let db=storage::open()?;
    let mut q=db.prepare("SELECT session,count(*),avg(cpu),avg(gpu),avg(ram_mib) FROM measurements GROUP BY session HAVING count(cpu)>=10 AND count(ram_mib)>=10 ORDER BY session DESC LIMIT 6")?;
    let runs=q.query_map([],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,f64>(2)?,r.get::<_,Option<f64>>(3)?,r.get::<_,f64>(4)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
    let Some(&(id,n,cpu,gpu,ram))=runs.first() else{return Ok("Record at least ten seconds with CPU and RAM readings, then stop and try again.".into())};
    let total=crate::counters::read().1.ok_or("RAM capacity unavailable")?.1 as f64/1048576.;
    if total<=0.{return Err("RAM capacity unavailable".into())}
    let memory=100.*ram/total;
    let mut s=format!("Offline rules • session {id} • {n} samples\nAverage CPU {cpu:.1}%    GPU {}    RAM {memory:.1}% of this PC\n",gpu.map(|v|format!("{v:.1}%")).unwrap_or_else(||"unavailable".into()));
    if runs.len()>1{
        let prior=runs[1..].iter().map(|r|r.2).sum::<f64>()/(runs.len()-1) as f64;
        s+=&format!("CPU {:+.1} percentage points versus the {} preceding sessions. Workloads can differ.\n",cpu-prior,runs.len()-1);
    }
    s+=&suggest(cpu,gpu,memory);
    s+="\nCompare three matched pairs before attributing a change to Gaming Mode.";
    Ok(s)
}
#[test] fn advice_ignores_missing_sensors(){
    assert!(!suggest(45.,None,30.).contains("GPU load"));
    assert!(suggest(92.,Some(99.),88.).contains("Memory growth"));
}
