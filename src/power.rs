use crate::{storage,system};
use rusqlite::OptionalExtension;
use satzcore::{reconcile,Undo};
type Result<T>=std::result::Result<T,Box<dyn std::error::Error>>;
pub const FAST:&str="8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

fn valid(s:&str)->bool{
    s.len()==36 && s.bytes().enumerate().all(|(i,c)| if matches!(i,8|13|18|23){c==b'-'}else{c.is_ascii_hexdigit()})
}
fn active()->Result<String>{
    let raw=system::output("powercfg.exe",&["/getactivescheme"])?;
    raw.split_whitespace().find(|s|valid(s)).map(str::to_ascii_lowercase).ok_or_else(||"Cannot identify current power scheme".into())
}
fn set(value:&str)->Result<()>{
    if !valid(value){return Err("Invalid scheme".into())}
    system::output("powercfg.exe",&["/setactive",value])?;
    if active()?!=value{return Err("Power change could not be verified".into())}
    Ok(())
}
pub fn enable()->Result<()>{
    let db=storage::journal()?;
    let old=active()?;
    if old==FAST {return Ok(())}
    db.execute("INSERT INTO changes VALUES(NULL,?1,'power',?2,?3,'prepared',1,unixepoch())",rusqlite::params![format!("{}",std::process::id()),old,FAST])?;
    let id=db.last_insert_rowid();
    if active()?!=old{return Err("Plan changed during review. Recheck recovery.".into())}
    if let Err(e)=set(FAST) {
        restore()?;
        return Err(e)
    }
    db.execute("UPDATE changes SET phase='applied' WHERE id=?1",[id])?;
    Ok(())
}
pub fn restore()->Result<String>{
    let db=storage::journal()?;
    let row=db.query_row("SELECT id,old_state FROM changes WHERE target='power' AND temporary=1 AND phase!='restored' ORDER BY id DESC LIMIT 1",[],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?))).optional()?;
    let Some((id,old))=row else{return Ok("No temporary settings to restore.".into())};
    if !valid(&old){return Err("Invalid saved plan. Review Windows Power Options.".into())}
    match reconcile(&old,&FAST.to_owned(),&active()?) {
        Undo::AlreadyRestored=>{},
        Undo::Restore=>set(&old)?,
        Undo::Conflict=>{
            db.execute("UPDATE changes SET phase='conflict' WHERE id=?1",[id])?;
            return Err(format!("Another power plan was selected outside SaTzCore. It was preserved. Original plan {old}. Choose it in Power Options, then retry recovery.").into())
        }
    }
    db.execute("UPDATE changes SET phase='restored' WHERE id=?1",[id])?;
    Ok("Original power plan verified.".into())
}
#[cfg(test)] mod tests{
    #[test] fn plans(){assert!(super::valid(super::FAST));assert!(!super::valid("abcd & invalid"));}
}
