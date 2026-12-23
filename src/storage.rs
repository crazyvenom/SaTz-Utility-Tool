use rusqlite::{Connection,params};
use std::path::PathBuf;

pub fn directory() -> PathBuf {
    let folder=std::env::current_exe().expect("executable path").parent().unwrap().to_owned();
    if folder.join("portable.flag").is_file() {folder.join("data")}
    else {local()}
}
pub fn local()->PathBuf {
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
