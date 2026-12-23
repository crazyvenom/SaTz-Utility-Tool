use crate::{storage,system::Result};
use std::collections::BTreeMap;
use rusqlite::Connection;

pub const OPTIONS:&[(&str,&[&str])]=&[
 ("profile",&["Maximum Gaming","Valorant","MuMu","Custom"]),
 ("record",&["Manual","Gaming session","Load spikes","Off"]),
 ("memory",&["Pressure","Manual","Threshold","Boost only"]),
 ("updates",&["On launch","Manual"]),
 ("privacy",&["Ask before lookup","Local only","Hash on scan"]),
 ("poll",&["1","2","5","10"]),
 ("threshold",&["85","75","80","90","95"]),
 ("boost",&["Review apps","Review apps + trim","Review only"]),
 ("shortcuts",&["Classic","Gaming"]),
 ("charts",&["Show","NVIDIA","Hide"]),
 ("target",&["400","120","144","165","240","360","480"]),
 ("reminders",&["On","Off"]),
 ("power",&["High Performance","Keep current"])
];

#[derive(Clone,Default)]
pub struct Prefs(BTreeMap<String,String>);
impl Prefs{
 pub fn get(&self,k:&str)->&str{
    if PER_PROFILE.contains(&k){
        if let Some(value)=self.0.get(&scoped(self.get("profile"),k)){return value}
    }
    self.0.get(k).map(String::as_str).unwrap_or_else(||OPTIONS.iter().find(|(key,_)|*key==k).unwrap().1[0])
 }
 pub fn from_db(db:&Connection)->Result<Self>{
    let mut prefs=Self::default();
    let mut q=db.prepare("SELECT name,value FROM preferences WHERE name NOT LIKE 'close:%'")?;
    for row in q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))?{
        let (k,v)=row?;
        if safe_option(&k,&v){prefs.0.insert(k,v);}
    }
    Ok(prefs)
 }
 pub fn load()->Result<Self>{Self::from_db(&storage::open()?)}
 pub fn snapshot(&self)->BTreeMap<String,String>{
    let mut all=BTreeMap::new();
    for &(key,values) in OPTIONS{
        if PER_PROFILE.contains(&key){
            for profile in OPTIONS.iter().find(|(k,_)|*k=="profile").unwrap().1{
                let name=scoped(profile,key);
                let value=self.0.get(&name).or_else(||self.0.get(key)).map(String::as_str).unwrap_or(values[0]);
                all.insert(name,value.into());
            }
        }else{all.insert(key.into(),self.get(key).into());}
    }
    all
 }
 pub fn cycle(key:&str)->Result<String>{
    let db=storage::open()?;
    let p=Self::from_db(&db)?;
    let values=OPTIONS.iter().find(|(k,_)|*k==key).ok_or("Invalid option")?.1;
    let i=values.iter().position(|s|*s==p.get(key)).unwrap();
    let value=values[(i+1)%values.len()];
    if key=="privacy" && value=="Hash on scan" && !crate::confirm("Open a VirusTotal browser report for each manually scanned file? The SHA-256 fingerprint can identify the file. SaTzCore does not upload the file."){return Ok("Canceled".into())}
    if key=="target" && matches!(p.get("profile"),"MuMu"|"Valorant"){
        return Ok(format!("{} uses {} FPS. Choose Custom to change the target.",p.get("profile"),p.target()))
    }
    select(&db,key,value)?;
    Ok(format!("{key}   •   {value}\nSelect this action again to cycle through {}.\n\n{}",values.join(" / "),Self::from_db(&db)?.show()))
 }
 pub fn show(&self)->String{
    let mut s=String::new();
    for (key,_) in OPTIONS {if *key=="target"{s+=&format!("target     {} FPS\n",self.target())}else{s+=&format!("{key}     {}\n",self.get(key))}}
    s
 }
 pub fn target(&self)->f64{
    match self.get("profile") {"MuMu"=>120.,"Valorant"=>400.,_=>self.get("target").parse().unwrap_or(400.)}
 }
}
fn valid(k:&str,v:&str)->bool{OPTIONS.iter().any(|(key,vs)|*key==k && vs.contains(&v))}
pub fn export()->Result<String>{
    let mut settings=Prefs::load()?.snapshot();
    settings.remove("privacy");settings.remove("updates");
    let retention:serde_json::Value=serde_json::from_str(&storage::settings()?)?;
    Ok(serde_json::to_string_pretty(&serde_json::json!({"format":2,"settings":settings,"retention":retention}))?)
}
pub fn import(db:&mut Connection,v:serde_json::Value)->Result<()> {
    if v["format"]!=1 && v["format"]!=2{return Err("Unsupported settings format".into())}
    let settings:BTreeMap<String,String>=serde_json::from_value(v["settings"].clone())?;
    let days:BTreeMap<String,u32>=serde_json::from_value(v["retention"].clone())?;
    let tx=db.transaction()?;
    let profile=settings.get("profile").cloned().unwrap_or_else(||"Maximum Gaming".into());
    for (k,val) in settings{
        if k=="updates" || k=="privacy" || !safe_option(&k,&val){return Err("Unknown or protected preference".into())}
        let name=if PER_PROFILE.contains(&k.as_str()){scoped(&profile,&k)}else{k};
        tx.execute("INSERT OR REPLACE INTO preferences VALUES(?1,?2)",[name,val])?;
    }
    for (k,d) in days{
        if !(1..=3650).contains(&d)||tx.execute("UPDATE retention SET days=?1 WHERE category=?2",rusqlite::params![d,k])?!=1{return Err("Invalid retention policy".into())}
    }
    tx.commit()?;
    Ok(())
}
pub fn due(db:&Connection)->Result<Vec<String>>{
    let mut result=Vec::new();
    for (k,days,label) in [("scan",7,"Manual scan"),("optimization",7,"Optimization review"),("benchmark",30,"Performance comparison")]{
        let due:bool=db.query_row("SELECT NOT EXISTS(SELECT 1 FROM history WHERE category=?1 AND recorded >= unixepoch()-86400*?2)",rusqlite::params![k,days],|r|r.get(0))?;
        if due {result.push(label.to_string())}
    }
    Ok(result)
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn profile_does_not_import_approval(){
    let mut db=Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("../schema.sql")).unwrap();
    for key in ["close:app","privacy","unknown"]{
      let value=serde_json::json!({"format":1,"settings":{(key):"Hash on scan"},"retention":{}});
      assert!(import(&mut db,value).is_err());
    }
    let value=serde_json::json!({"format":1,"settings":{"profile":"MuMu"},"retention":{"session":0}});
    assert!(import(&mut db,value).is_err());
    assert_eq!(Prefs::from_db(&db).unwrap().get("profile"),"Maximum Gaming");
    let good=serde_json::json!({"format":1,"settings":{"profile":"MuMu"},"retention":{"session":20}});
    import(&mut db,good).unwrap();
    assert_eq!(Prefs::from_db(&db).unwrap().target(),120.);
    assert_eq!(due(&db).unwrap().len(),3);
    db.execute("INSERT INTO history(category,recorded,summary) VALUES('scan',unixepoch(),'fixture')",[]).unwrap();
    assert_eq!(due(&db).unwrap().len(),2);
 }
}

const PER_PROFILE:&[&str]=&["shortcuts","record","memory","poll","threshold","boost","charts","target","power"];
fn scoped(profile:&str,key:&str)->String{format!("profile/{profile}/{key}")}
fn safe_option(name:&str,value:&str)->bool{
    if let Some(pair)=name.strip_prefix("profile/"){
        return pair.split_once('/').is_some_and(|(profile,key)|valid("profile",profile)&&PER_PROFILE.contains(&key)&&valid(key,value))
    }
    valid(name,value)
}
fn select(db:&Connection,key:&str,value:&str)->Result<()>{
    if !valid(key,value){return Err("Invalid setting".into())}
    let name=if PER_PROFILE.contains(&key){
        scoped(Prefs::from_db(db)?.get("profile"),key)
    }else{key.into()};
    db.execute("INSERT OR REPLACE INTO preferences VALUES(?1,?2)",[name.as_str(),value])?;
    Ok(())
}
#[test] fn separate_rules(){
    let mut db=Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("../schema.sql")).unwrap();
    select(&db,"profile","MuMu").unwrap();
    select(&db,"record","Gaming session").unwrap();
    select(&db,"power","Keep current").unwrap();
    select(&db,"profile","Valorant").unwrap();
    let a=Prefs::from_db(&db).unwrap();
    assert_eq!(a.get("record"),"Manual");
    assert_eq!(a.get("power"),"High Performance");
    let mut settings=a.snapshot();
    settings.remove("privacy");settings.remove("updates");
    db.execute("DELETE FROM preferences",[]).unwrap();
    import(&mut db,serde_json::json!({"format":2,"settings":settings,"retention":{}})).unwrap();
    select(&db,"profile","MuMu").unwrap();
    assert_eq!(Prefs::from_db(&db).unwrap().get("record"),"Gaming session");
    assert!(!safe_option("profile/MuMu/privacy","Hash on scan"));
    assert!(!safe_option("profile/MuMu/close:a","review"));
}

pub fn privacy()->Result<String>{
    let db=storage::open()?;
    let current=Prefs::from_db(&db)?;
    let local=current.get("privacy")!="Local only" || current.get("updates")!="Manual";
    let (mode,updates,review)=if local{
        ("Local only","Manual","Use local-only file scans and disable automatic release checks? Windows protection remains independent. Explicit network tests can still go online.")
    }else{
        ("Ask before lookup","On launch","Restore launch checks on GitHub and ask before browser fingerprint lookups? Defender may use its own cloud settings.")
    };
    if !crate::confirm(review){return Ok("Canceled".into())}
    db.execute("INSERT OR REPLACE INTO preferences VALUES('privacy',?1),('updates',?2)",[mode,updates])?;
    Ok(format!("Scanning • {mode}\nRelease checks • {updates}\nNo Windows, browser or credential settings changed."))
}
