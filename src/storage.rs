use rusqlite::{Connection,params};
use std::path::PathBuf;

pub fn directory() -> PathBuf {
    let folder=std::env::current_exe().expect("executable path").parent().unwrap().to_owned();
    if folder.join("portable.flag").is_file() {
        if std::env::args().any(|s|s=="--smoke-test"){folder.join(local().file_name().unwrap())}else{folder.join("data")}
    }
    else {local()}
}
pub fn local()->PathBuf {
    if std::env::args().any(|s|s=="--smoke-test"){
        static TEMP:std::sync::OnceLock<PathBuf>=std::sync::OnceLock::new();
        return TEMP.get_or_init(||{
            let folder=std::env::temp_dir().join(format!("SaTzCore-test-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
            std::fs::create_dir(&folder).unwrap();
            folder
        }).clone()
    }
    PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("Windows user profile")).join("SaTzCore")
}
pub fn read_only()->rusqlite::Result<Connection>{Connection::open_with_flags(directory().join("history.sqlite"),rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)}
pub fn open()->rusqlite::Result<Connection>{
    let dir=directory();
    let _=std::fs::create_dir_all(&dir);
    let db=Connection::open(dir.join("history.sqlite"))?;
    db.execute_batch(include_str!("../schema.sql"))?;
    db.execute("DELETE FROM history WHERE recorded < unixepoch() - 86400 * (SELECT days FROM retention WHERE retention.category=history.category)",[])?;
    Ok(db)
}
pub fn log(category:&str,summary:&str)->rusqlite::Result<()>{
    open()?.execute("INSERT INTO history(category,recorded,summary) VALUES (?1,unixepoch(),?2)",params![category,summary])?;
    Ok(())
}
pub fn history()->rusqlite::Result<String>{
    let db=open()?;
    let mut q=db.prepare("SELECT datetime(recorded,'unixepoch','localtime'),category,summary FROM history WHERE summary NOT LIKE 'metric|%' ORDER BY id DESC LIMIT 60")?;
    let rows=q.query_map([],|r|Ok(format!("{}   {}\n{}\n",r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?)))?;
    let rows=rows.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(if rows.is_empty(){"No recorded sessions or benchmarks yet.".into()}else{rows.join("\n")})
}
pub fn journal()->rusqlite::Result<Connection>{
    let _=std::fs::create_dir_all(local());
    let db=Connection::open(local().join("recovery.sqlite"))?;
    db.execute_batch(include_str!("../journal.sql"))?;
    db.execute_batch("CREATE UNIQUE INDEX IF NOT EXISTS active_change ON changes(target) WHERE phase IN ('prepared','applied','conflict','failed');")?;
    Ok(db)
}
pub fn settings()->Result<String,Box<dyn std::error::Error>>{
    let db=open()?;
    let mut q=db.prepare("SELECT category,days FROM retention ORDER BY category")?;
    let entries=q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,u32>(1)?)))?.collect::<rusqlite::Result<std::collections::BTreeMap<_,_>>>()?;
    Ok(serde_json::to_string_pretty(&entries)?)
}
pub fn update(entries:std::collections::BTreeMap<String,u32>)->Result<(),Box<dyn std::error::Error>>{
    let mut db=open()?;
    let tx=db.transaction()?;
    for (key,days) in entries {
        if !(1..=3650).contains(&days) || tx.execute("UPDATE retention SET days=?1 WHERE category=?2",params![days,key])?!=1 {return Err("Invalid category or retention".into())}
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn retention_and_dates(){
        let db=Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../schema.sql")).unwrap();
        assert!(db.execute("UPDATE retention SET days=0",[]).is_err());
        assert_eq!(db.query_row("SELECT days FROM retention WHERE category='session'",[],|r|r.get::<_,i32>(0)).unwrap(),30);
    }
}

pub type Sample=(u64,Option<f64>,Option<f64>,Option<u64>);
pub fn store_session(db:&mut Connection,summary:&str,samples:&[Sample])->rusqlite::Result<()>{
    let tx=db.transaction()?;
    tx.execute("INSERT INTO history(category,recorded,summary) VALUES('session',unixepoch(),?1)",[summary])?;
    let id=tx.last_insert_rowid();
    {
        let mut stmt=tx.prepare("INSERT INTO measurements VALUES(?1,?2,?3,?4,?5)")?;
        for (t,cpu,gpu,ram) in samples {stmt.execute(params![id,t,cpu,gpu,ram])?;}
    }
    tx.commit()
}
pub fn export_samples()->crate::system::Result<String>{
    let db=open()?;
    let mut q=db.prepare("SELECT elapsed_ms,cpu,gpu,ram_mib FROM measurements WHERE session=(SELECT max(session) FROM measurements) ORDER BY elapsed_ms")?;
    let rows=q.query_map([],|r|Ok((r.get::<_,u64>(0)?,r.get::<_,Option<f64>>(1)?,r.get::<_,Option<f64>>(2)?,r.get::<_,Option<u64>>(3)?)))?;
    let path=rfd::FileDialog::new().set_file_name("SaTzCore-session.csv").save_file().ok_or("Canceled")?;
    let mut writer=csv::Writer::from_writer(std::fs::File::create_new(path)?);
    writer.write_record(["elapsed_ms","cpu_percent","gpu_percent","used_ram_mib"])?;
    let mut n=0;
    for row in rows{writer.serialize(row?)?;n+=1;}
    writer.flush()?;
    Ok(format!("Exported {n} samples from the most recent nonempty session. Blank readings are unavailable."))
}
#[cfg(test)] mod series_tests{
    use super::*;
    #[test] fn deletion_cascades(){
        let mut db=Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../schema.sql")).unwrap();
        store_session(&mut db,"test",&[(0,Some(10.),None,Some(300)),(1000,None,Some(3.),None)]).unwrap();
        let count=||db.query_row("SELECT count(*) FROM measurements",[],|r|r.get::<_,usize>(0)).unwrap();
        assert_eq!(count(),2);
        db.execute("DELETE FROM history",[]).unwrap();
        assert_eq!(count(),0);
    }
}

pub fn clear(category:&str)->crate::system::Result<String>{
    let category=category.trim();
    let mut db=open()?;
    let valid=db.query_row("SELECT EXISTS(SELECT 1 FROM retention WHERE category=?)",[category],|r|r.get::<_,bool>(0))?;
    if !valid{return Ok("Enter one history category first • session, benchmark, sensors, scan, diagnostics or optimization. Recovery and settings are kept.".into())}
    let tx=db.transaction()?;
    let n=tx.query_row("SELECT COUNT(*) FROM history WHERE category=?",[category],|r|r.get::<_,i64>(0))?;
    if n==0{return Ok("No matching records.".into())}
    if !crate::confirm(&format!("Permanently delete {n} {category} history records and associated samples? This cannot be undone. Recovery and preferences stay unchanged.")){return Ok("Canceled".into())}
    let changed=tx.execute("DELETE FROM history WHERE category=?",[category])?;
    tx.commit()?;
    Ok(format!("Deleted {changed} records from {category}."))
}
