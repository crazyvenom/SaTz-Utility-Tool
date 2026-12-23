use crate::{storage,system::Result};
use std::collections::BTreeMap;
use rusqlite::Connection;

pub const OPTIONS:&[(&str,&[&str])]=&[
 ("profile",&["Maximum Gaming","Valorant","MuMu","Custom"]),
 ("record",&["Manual","Gaming session","Load spikes","Off"]),
 ("memory",&["Pressure","Manual","Threshold","Boost only"]),
 ("privacy",&["Ask before lookup","Local only","Hash on scan"]),
 ("poll",&["1","2","5","10"]),
 ("threshold",&["85","75","80","90","95"]),
 ("boost",&["Review apps","Review apps + trim","Review only"]),
 ("charts",&["Show","Hide"]),
 ("target",&["400","120","144","165","240","360","480"]),
 ("reminders",&["On","Off"]),
 ("power",&["High Performance","Keep current"])
];

#[derive(Clone,Default)]
pub struct Prefs(BTreeMap<String,String>);
impl Prefs{
 pub fn get(&self,k:&str)->&str{
    self.0.get(k).map(String::as_str).unwrap_or_else(||OPTIONS.iter().find(|(key,_)|*key==k).unwrap().1[0])
 }
 pub fn from_db(db:&Connection)->Result<Self>{
    let mut prefs=Self::default();
    let mut q=db.prepare("SELECT name,value FROM preferences WHERE name NOT LIKE 'close:%'")?;
    for row in q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))?{
        let (k,v)=row?;
        if valid(&k,&v){prefs.0.insert(k,v);}
    }
    Ok(prefs)
 }
 pub fn load()->Result<Self>{Self::from_db(&storage::open()?)}
 pub fn snapshot(&self)->BTreeMap<String,String>{
    OPTIONS.iter().map(|(k,_)|(k.to_string(),self.get(k).to_string())).collect()
 }
 pub fn cycle(key:&str)->Result<String>{
    let db=storage::open()?;
    let p=Self::from_db(&db)?;
    let values=OPTIONS.iter().find(|(k,_)|*k==key).ok_or("Invalid option")?.1;
    let i=values.iter().position(|s|*s==p.get(key)).unwrap();
    let value=values[(i+1)%values.len()];
    if key=="privacy" && value=="Hash on scan" && !crate::confirm("Open a VirusTotal browser report for each manually scanned file? The SHA-256 fingerprint can identify the file. SaTzCore does not upload the file."){return Ok("Canceled".into())}
    db.execute("INSERT OR REPLACE INTO preferences(name,value) VALUES(?1,?2)",[key,value])?;
    Ok(format!("{key}   •   {value}\nSelect this action again to cycle through {}.\n\n{}",values.join(" / "),Self::from_db(&db)?.show()))
 }
 pub fn show(&self)->String{
    let mut s=String::new();
    for (key,_) in OPTIONS {s+=&format!("{key}     {}\n",self.get(key))}
    s
 }
 pub fn target(&self)->f64{
    match self.get("profile") {"MuMu"=>120.,"Valorant"=>400.,_=>self.get("target").parse().unwrap_or(400.)}
 }
}
fn valid(k:&str,v:&str)->bool{OPTIONS.iter().any(|(key,vs)|*key==k && vs.contains(&v))}
pub fn export()->Result<String>{
    let mut settings=Prefs::load()?.snapshot();
    settings.remove("privacy");
    let retention:serde_json::Value=serde_json::from_str(&storage::settings()?)?;
    Ok(serde_json::to_string_pretty(&serde_json::json!({"format":1,"settings":settings,"retention":retention}))?)
}
pub fn import(db:&mut Connection,v:serde_json::Value)->Result<()> {
    if v["format"]!=1{return Err("Unsupported settings format".into())}
    let settings:BTreeMap<String,String>=serde_json::from_value(v["settings"].clone())?;
    let days:BTreeMap<String,u32>=serde_json::from_value(v["retention"].clone())?;
    let tx=db.transaction()?;
    for (k,val) in settings{
        if k=="privacy" || !valid(&k,&val){return Err("Unknown or protected preference".into())}
        tx.execute("INSERT OR REPLACE INTO preferences VALUES(?1,?2)",[k,val])?;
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
