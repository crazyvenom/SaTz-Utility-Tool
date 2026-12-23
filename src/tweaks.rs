// Only reversible animation preferences are writable here. No generic registry editor.
use crate::{storage,system::Result};
use rusqlite::{Connection,OptionalExtension};
use satzcore::{reconcile,Undo};
use std::ffi::c_void;

#[derive(Clone,Copy)]
enum Setting { Menu, Client }
impl Setting {
    fn id(self)->&'static str {match self{Self::Menu=>"Menu animations",Self::Client=>"Window animations"}}
    fn code(self)->u32 {match self{Self::Menu=>0x1002,Self::Client=>0x1042}}
}
#[link(name="user32")]
extern "system" {fn SystemParametersInfoW(action:u32,n:u32,param:*mut c_void,flags:u32)->i32;}
trait Switch {
    fn read(&self)->Result<bool>;
    fn write(&self,value:bool)->Result<()>;
}
impl Switch for Setting {
    fn read(&self)->Result<bool>{
        let mut value=0i32;
        // GET operations receive a writable BOOL pointer.
        if unsafe{SystemParametersInfoW(self.code(),0,(&mut value as *mut i32).cast(),0)}==0{
            return Err(std::io::Error::last_os_error().into())
        }
        Ok(value!=0)
    }
    fn write(&self,value:bool)->Result<()>{
        // For these two SET operations pvParam carries the boolean itself.
        if unsafe{SystemParametersInfoW(self.code()+1,0,value as usize as *mut c_void,3)}==0{
            return Err(std::io::Error::last_os_error().into())
        }
        if self.read()?!=value{return Err("Windows did not retain the requested preference.".into())}
        Ok(())
    }
}

fn change(db:&Connection,key:&str,switch:&impl Switch,undo:bool,ask:impl FnOnce(&str)->bool)->Result<String>{
    let old=switch.read()?;
    let staged=db.query_row("SELECT id,old_state,requested FROM changes WHERE target=?1 AND temporary=0 AND phase!='restored' ORDER BY id DESC LIMIT 1",[key],
        |r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?))).optional()?;
    if undo{
        let (id,original,expected)=staged.ok_or("No saved change for this setting.")?;
        let original=original.parse::<bool>()?;
        let expected=expected.parse::<bool>()?;
        match reconcile(&original,&expected,&old){
            Undo::AlreadyRestored=>{},
            Undo::Conflict=>return Err("Value changed externally. Undo skipped.".into()),
            Undo::Restore=>{
                if !ask(&format!("Restore {key} to {original}?")){return Ok("Canceled".into())}
                if switch.read()?!=expected{return Err("Windows changed during review. Try again.".into())}
                switch.write(original)?;
            }
        }
        db.execute("UPDATE changes SET phase='restored' WHERE id=?1",[id])?;
        return Ok(format!("Restored {key}."));
    }
    if staged.is_some(){return Err("A change is already recorded. Use the Undo action.".into())}
    if !old{return Ok(format!("{key} are already off. No change made."))}
    if !ask(&format!("Turn off {key} for your Windows user account? This reduces visual motion and persists after exit. Use Undo to restore the original preference.")){return Ok("Canceled".into())}
    if switch.read()?!=old{return Err("Value changed while awaiting confirmation.".into())}
    db.execute("INSERT INTO changes VALUES(NULL,'ui',?1,'true','false','prepared',0,unixepoch())",[key])?;
    let id=db.last_insert_rowid();
    switch.write(false)?;
    db.execute("UPDATE changes SET phase='applied' WHERE id=?1",[id])?;
    Ok(format!("{key} disabled. The original value is in Recovery log."))
}
pub fn run(action:&str)->Result<String>{
    let key=if action.contains("menu"){Setting::Menu}else{Setting::Client};
    change(&storage::journal()?,key.id(),&key,action.starts_with("Undo"),crate::confirm)
}
#[cfg(test)] mod tests{
    use super::*;
    use std::cell::Cell;
    struct TestSwitch(Cell<bool>);
    impl Switch for TestSwitch{
        fn read(&self)->Result<bool>{Ok(self.0.get())}
        fn write(&self,val:bool)->Result<()>{self.0.set(val);Ok(())}
    }
    #[test] fn approval_snapshot_and_recovery(){
        let db=Connection::open_in_memory().unwrap();
        let item=TestSwitch(Cell::new(true));
        assert!(change(&db,"test",&item,false,|_|true).is_err());
        assert!(item.read().unwrap());
        db.execute_batch(include_str!("../journal.sql")).unwrap();
        change(&db,"test",&item,false,|_|false).unwrap();
        assert!(item.read().unwrap());
        change(&db,"test",&item,false,|_|true).unwrap();
        assert!(!item.read().unwrap());
        change(&db,"test",&item,true,|_|true).unwrap();
        assert!(item.read().unwrap());
    }
}
