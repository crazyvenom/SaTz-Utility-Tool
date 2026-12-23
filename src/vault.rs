// Local recovery vault. Use a locked source handle throughout verification and
// retirement. The encrypted payload includes its own name, kind and fingerprint.
use crate::{confirm,storage,system::Result};
use std::{path::{Path,PathBuf},fs::{self,OpenOptions},io::{Read,Write},os::windows::fs::{OpenOptionsExt,MetadataExt},ffi::c_void,os::windows::io::AsRawHandle,ptr};
use sha2::{Sha256,Digest};
const LIMIT:u64=64*1024*1024;
const REPARSE:u32=0x400;
#[repr(C)] struct Blob{len:u32,data:*mut u8}
#[link(name="crypt32")]
extern "system"{
    fn CryptProtectData(input:*const Blob,description:*const u16,entropy:*const Blob,reserved:*mut c_void,prompt:*mut c_void,flags:u32,out:*mut Blob)->i32;
    fn CryptUnprotectData(input:*const Blob,description:*mut *mut u16,entropy:*const Blob,reserved:*mut c_void,prompt:*mut c_void,flags:u32,out:*mut Blob)->i32;
}
#[link(name="kernel32")]
extern "system"{
    fn LocalFree(mem:*mut c_void)->*mut c_void;
    fn GetFileInformationByHandleEx(file:*mut c_void,class:u32,info:*mut c_void,size:u32)->i32;
    fn SetFileInformationByHandle(file:*mut c_void,class:u32,info:*const c_void,size:u32)->i32;
}
fn crypt(bytes:&[u8],seal:bool)->Result<Vec<u8>>{
    let src=Blob{len:bytes.len().try_into()?,data:bytes.as_ptr() as *mut u8};
    let mut dst=Blob{len:0,data:ptr::null_mut()};
    // DPAPI owns the output until LocalFree. UI forbidden, current user scope.
    unsafe{
        let status=if seal{CryptProtectData(&src,ptr::null(),ptr::null(),ptr::null_mut(),ptr::null_mut(),1,&mut dst)}
        else{CryptUnprotectData(&src,ptr::null_mut(),ptr::null(),ptr::null_mut(),ptr::null_mut(),1,&mut dst)};
        if status==0{return Err(std::io::Error::last_os_error().into())}
        let data=std::slice::from_raw_parts(dst.data,dst.len as usize).to_vec();
        LocalFree(dst.data.cast());
        Ok(data)
    }
}
fn roots(kind:&str)->Result<Vec<PathBuf>>{
    if matches!(kind,"cleanup"|"temp-log"){return Ok(vec![std::env::temp_dir()])}
    if kind=="crash-dump"{return Ok(vec![PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Profile unavailable")?).join("CrashDumps")])}
    if kind!="quarantine"{return Err("Unknown recovery category".into())}
    let home=PathBuf::from(std::env::var_os("USERPROFILE").ok_or("User profile missing")?);
    Ok(vec![home.join("Downloads"),home.join("Desktop")])
}
fn clean_name(name:&str)->bool{
    !name.is_empty() && name!="." && name!=".." && !name.ends_with([' ','.']) &&
    !name.chars().any(|c|c.is_control()||matches!(c,':'|'/'|'\\'|'\u{202e}'))
}
fn checked_dir(dir:&Path)->Result<()>{
    for p in dir.ancestors(){
        let m=fs::symlink_metadata(p)?;
        if !m.is_dir() || m.file_attributes()&REPARSE!=0{return Err("Linked folders are excluded".into())}
    }
    Ok(())
}
fn fingerprint(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn eligible(name:&str,meta:&fs::Metadata,kind:&str)->bool{
    if !clean_name(name)||!meta.is_file()||meta.len()>LIMIT||meta.file_attributes()&(REPARSE|1|2|4)!=0 {return false}
    if kind=="quarantine"{return true}
    let (suffix,days)=match kind{
        "cleanup"=>(".tmp",7),"temp-log"=>(".log",30),"crash-dump"=>(".dmp",30),_=>return false
    };
    name.to_ascii_lowercase().ends_with(suffix) &&
        meta.modified().ok().and_then(|t|t.elapsed().ok()).is_some_and(|t|t.as_secs()>days*86400)
}
fn store_dir()->Result<PathBuf>{
    let p=storage::local().join("Recovery");
    fs::create_dir_all(&p)?;
    checked_dir(&p)?;
    Ok(p)
}
fn protected_path(dir:&Path,name:&str)->Result<PathBuf>{
    checked_dir(dir)?;
    if !clean_name(name){return Err("Invalid filename".into())}
    Ok(dir.join(name))
}
// Only the primary data stream is backed up. Reject multiple names and
// additional data streams. A quarantine restore writes a fresh Internet zone.
fn single_source(file:&fs::File,kind:&str)->Result<()>{
    let mut data=[0u64;512];
    let handle=file.as_raw_handle();
    for class in [1,7] { // FileStandardInfo and FileStreamInfo
        if unsafe{GetFileInformationByHandleEx(handle,class,data.as_mut_ptr().cast(),4096)}==0{
            return Err(std::io::Error::last_os_error().into())
        }
        if class==1 && data[2] as u32!=1{return Err("Multiple file names are unsupported".into())}
    }
    let bytes=unsafe{std::slice::from_raw_parts(data.as_ptr().cast::<u8>(),4096)};
    let mut entry=bytes;
    loop{
        if entry.len()<24{return Err("Missing stream information".into())}
        let next=u32::from_le_bytes(entry[..4].try_into()?) as usize;
        let n=u32::from_le_bytes(entry[4..8].try_into()?) as usize;
        if n%2!=0 || n>entry.len()-24{return Err("Invalid stream length".into())}
        let name=String::from_utf16(&entry[24..24+n].chunks_exact(2).map(|p|u16::from_le_bytes([p[0],p[1]])).collect::<Vec<_>>())?;
        if name!="::$DATA" && !(kind=="quarantine" && name==":Zone.Identifier:$DATA"){
            return Err("Additional file data streams cannot be recovered. Original retained.".into())
        }
        if next==0{return Ok(())}
        if next<24+n || next>=entry.len(){return Err("Invalid stream offset".into())}
        entry=&entry[next..];
    }
}
fn stage(root:&Path,name:&str,kind:&str,approve:impl FnOnce(&str)->bool,boxdir:&Path)->Result<String>{
    let path=protected_path(root,name)?;
    let mut original=OpenOptions::new().read(true).access_mode(0x80010000).share_mode(0).custom_flags(0x00200000).open(&path)?;
    let meta=original.metadata()?;
    if !eligible(name,&meta,kind){return Err("Ineligible, linked or protected item, or larger than 64 MiB.".into())}
    single_source(&original,kind)?;
    let mut bytes=vec![];
    original.read_to_end(&mut bytes)?;
    let hash=fingerprint(&bytes);
    let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis().to_string();
    if !approve(&format!("Move {} into encrypted {kind}?\n{} bytes   SHA-256 {hash}\nThe original will be removed after verification. Recovery ID {id}. Only file contents are backed up. Restoration replaces download metadata with an Internet warning for quarantine.",path.display(),bytes.len())){return Ok("Canceled".into())}
    let mut payload=serde_json::to_vec(&serde_json::json!({"kind":kind,"name":name,"root":root.to_str().ok_or("Unicode path required")?,"hash":hash,"id":id}))?;
    payload.push(10);
    payload.extend_from_slice(&bytes);
    let dst=protected_path(boxdir,&format!("{id}.sealed"))?;
    let mut target=OpenOptions::new().read(true).write(true).create_new(true).share_mode(0).open(&dst)?;
    target.write_all(&crypt(&payload,true)?)?;
    target.sync_all()?;
    use std::io::Seek;
    target.rewind()?;
    let mut check=vec![];
    target.read_to_end(&mut check)?;
    if crypt(&check,false)?!=payload{return Err("Backup verification failed. Source retained.".into())}
    // Verify the complete on-disk representation as well as the restored data.
    // The separate digest is itself protected for the current Windows user.
    let manifest=protected_path(boxdir,&format!("{id}.receipt"))?;
    let receipt=format!("{id}:{}",fingerprint(&check));
    let mut approval=OpenOptions::new().create_new(true).write(true).read(true).share_mode(0).open(&manifest)?;
    approval.write_all(&crypt(receipt.as_bytes(),true)?)?;
    approval.sync_all()?;
    approval.rewind()?;
    let mut persisted=vec![];
    approval.read_to_end(&mut persisted)?;
    if crypt(&persisted,false)?!=receipt.as_bytes(){return Err("Receipt verification failed. Source retained.".into())}
    single_source(&original,kind)?;
    // FileDispositionInfo uses a BOOL. This retires only the already-open file.
    let delete=1i32;
    if unsafe{SetFileInformationByHandle(original.as_raw_handle(),4,(&delete as *const i32).cast(),4)}==0{
        return Err(format!("Original retained. Recovery copy {id} exists. {}",std::io::Error::last_os_error()).into())
    }
    drop(original);
    Ok(format!("{kind}   ID {id}   {} bytes safely staged. Encrypted recovery still occupies disk space.",bytes.len()))
}
fn unpack(boxdir:&Path,id:&str)->Result<(serde_json::Value,Vec<u8>)>{
    if id.is_empty()||id.len()>24||!id.bytes().all(|v|v.is_ascii_digit()){return Err("Enter the numeric ID from Recovery log".into())}
    let path=protected_path(boxdir,&format!("{id}.sealed"))?;
    let mut file=OpenOptions::new().read(true).custom_flags(0x00200000).open(path)?;
    let m=file.metadata()?;
    if m.file_attributes()&REPARSE!=0||m.len()>LIMIT+65536{return Err("Invalid vault entry".into())}
    let mut data=vec![];
    file.read_to_end(&mut data)?;
    let receipt_path=protected_path(boxdir,&format!("{id}.receipt"))?;
    let receipt=OpenOptions::new().read(true).custom_flags(0x00200000).open(receipt_path)?;
    if receipt.metadata()?.file_attributes()&REPARSE!=0{return Err("Invalid receipt".into())}
    let mut expected=vec![];
    receipt.take(4096).read_to_end(&mut expected)?;
    if crypt(&expected,false)?!=format!("{id}:{}",fingerprint(&data)).as_bytes(){
        return Err("The stored backup changed. Recovery stopped.".into())
    }
    let mut raw=crypt(&data,false)?;
    let pos=raw.iter().position(|b|*b==10).ok_or("Invalid header")?;
    let v:serde_json::Value=serde_json::from_slice(&raw[..pos])?;
    let bytes=raw.split_off(pos+1);
    if v["id"]!=id||v["hash"]!=fingerprint(&bytes){return Err("Invalid identity or fingerprint".into())}
    Ok((v,bytes))
}
fn restore_to(boxdir:&Path,id:&str,kind:&str,allowed:&[PathBuf],approve:impl FnOnce(&str)->bool)->Result<String>{
    let (v,data)=unpack(boxdir,id)?;
    if v["kind"]!=kind{return Err("Wrong recovery category".into())}
    let root=allowed.iter().find(|p|p.to_str()==v["root"].as_str()).ok_or("Original location no longer supported")?;
    let path=protected_path(root,v["name"].as_str().ok_or("Invalid name")?)?;
    if !approve(&format!("Restore {}? Quarantined items can be unsafe. Existing files cannot be replaced.",path.display())){return Ok("Canceled".into())}
    let mut file=OpenOptions::new().create_new(true).write(true).read(true).share_mode(0).open(&path)?;
    if kind=="quarantine" {
        let mut ads=path.as_os_str().to_owned();
        ads.push(":Zone.Identifier");
        fs::write(ads,b"[ZoneTransfer]\r\nZoneId=3\r\n")?;
        if file.metadata()?.file_attributes()&0x400!=0 || file.metadata()?.len()!=0{return Err("Destination changed during recovery".into())}
    }
    file.write_all(&data)?;
    file.sync_all()?;
    use std::io::Seek;
    file.rewind()?;
    let mut readback=vec![];
    file.read_to_end(&mut readback)?;
    if data!=readback{return Err("Verification failed. Recovery copy retained.".into())}
    Ok(format!("Restored and verified {}. Recovery copy retained.",path.display()))
}
pub fn restore(id:&str,kind:&str)->Result<String>{
    let dir=store_dir()?;
    let id=id.trim();
    if kind=="cleanup"{
        let header=unpack(&dir,id)?.0;
        let actual=header["kind"].as_str().ok_or("Missing category")?;
        if !matches!(actual,"cleanup"|"temp-log"|"crash-dump"){return Err("Use Restore item for quarantine.".into())}
        return restore_to(&dir,id,actual,&roots(actual)?,confirm)
    }
    restore_to(&dir,id,kind,&roots(kind)?,confirm)
}
pub fn estimate(kind:&str)->Result<String>{
    let root=roots(kind)?.remove(0);
    checked_dir(&root)?;
    let mut count=0;
    let mut bytes=0u64;
    let mut skipped=0;
    for item in fs::read_dir(&root)?{
        let Ok(file)=item else{skipped+=1;continue};
        let Ok(m)=file.metadata() else{skipped+=1;continue};
        if file.file_name().to_str().is_some_and(|name|eligible(name,&m,kind)){
            count+=1;
            bytes+=m.len()
        }
    }
    Ok(format!("{kind}   {count} candidates   {:.2} MiB   {skipped} read errors\n{}",bytes as f64/1048576.,root.display()))
}
pub fn summary()->Result<String>{
    let mut s=String::from("Top-level files up to 64 MiB. Temporary .tmp files older than 7 days, temporary .log files and crash .dmp files older than 30 days. Names, streams, links and locks are rechecked during staging. Recovery copies take disk space.\n");
    for kind in ["cleanup","temp-log","crash-dump"]{
        s+=&format!("\n{}\n",estimate(kind).unwrap_or_else(|e|format!("{kind} unavailable • {e}")));
    }
    Ok(s)
}
pub fn move_selected(kind:&str)->Result<String>{
    let dirs=roots(kind)?;
    checked_dir(&dirs[0])?;
    let mut picker=rfd::FileDialog::new().set_directory(&dirs[0]);
    if kind!="quarantine"{
        let message=estimate(kind)?;
        if !confirm(&format!("{message}\nSelect files for reversible staging? Each item needs approval. These files can contain diagnostics. Backups consume disk space.")){return Ok("Canceled".into())}
        picker=picker.add_filter(kind,&[match kind{"cleanup"=>"tmp","temp-log"=>"log",_=>"dmp"}]);
    }
    let selected=picker.pick_files().ok_or("Canceled")?;
    if selected.len()>25{return Err("Choose up to 25 items per operation.".into())}
    let boxdir=store_dir()?;
    let mut report=vec![];
    for path in selected.iter().take(25){
        let Some(root)=dirs.iter().find(|r|path.parent()==Some(r.as_path())) else{
            report.push("Skipped. Select only files directly inside the offered folder.".to_string());continue
        };
        let name=path.file_name().and_then(|s|s.to_str()).ok_or("Invalid name")?;
        report.push(stage(root,name,kind,confirm,&boxdir).unwrap_or_else(|e|format!("Skipped {name}: {e}")));
    }
    Ok(report.join("\n"))
}
pub fn list()->Result<String>{
    let mut text=String::from("Encrypted recovery copies • enter a numeric ID to restore.\n");
    let dir=store_dir()?;
    let mut entries=fs::read_dir(&dir)?.filter_map(|e|e.ok()).map(|e|e.path())
        .filter(|path|path.extension().is_some_and(|s|s=="sealed")).collect::<Vec<_>>();
    entries.sort_unstable_by(|a,b|b.cmp(a));
    text+=&format!("{} stored copies. Showing up to 100 newest entries.\n",entries.len());
    for path in entries.into_iter().take(100){
        let id=path.file_stem().and_then(|s|s.to_str()).unwrap_or("");
        match unpack(&dir,id){
            Ok((v,data))=>text+=&format!("\n{id}    {}    {}    {} bytes",v["kind"],v["name"],data.len()),
            Err(_)=>text+=&format!("\n{id}   Cannot verify this copy")
        }
    }
    let db=storage::journal()?;
    let mut q=db.prepare("SELECT target,phase,datetime(created,'unixepoch','localtime'),old_state,requested FROM changes ORDER BY id DESC LIMIT 30")?;
    let records=q.query_map([],|r|Ok(format!("\n{}   {}   {}\nOriginal {}   Requested {}",r.get::<_,String>(2)?,r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?)))?;
    text+="\n\nSettings journal";
    for row in records{text+=&row?}
    Ok(text)
}
#[cfg(test)] mod tests{
 use super::*;
 #[test] fn secure_round_trip(){
    let temp=std::env::temp_dir().join(format!("satz-vault-test-{}",std::process::id()));
    fs::create_dir(&temp).unwrap();
    let src=temp.join("fixture.txt");
    fs::write(&src,b"benign fixture").unwrap();
    let alias=temp.join("alias.txt");
    fs::hard_link(&src,&alias).unwrap();
    assert!(stage(&temp,"fixture.txt","quarantine",|_|true,&temp).is_err());
    fs::remove_file(alias).unwrap();
    let stream=temp.join("fixture.txt:additional");
    fs::write(&stream,b"metadata").unwrap();
    assert!(stage(&temp,"fixture.txt","quarantine",|_|true,&temp).is_err());
    assert_eq!(fs::read(&stream).unwrap(),b"metadata");
    fs::remove_file(stream).unwrap();
    assert_eq!(stage(&temp,"fixture.txt","quarantine",|_|false,&temp).unwrap(),"Canceled");
    assert!(src.exists());
    let info=stage(&temp,"fixture.txt","quarantine",|_|true,&temp).unwrap();
    assert!(!src.exists());
    let id=info.split_whitespace().nth(2).unwrap();
    let restore=||restore_to(&temp,id,"quarantine",std::slice::from_ref(&temp),|_|true);
    restore().unwrap();
    assert_eq!(fs::read(&src).unwrap(),b"benign fixture");
    assert!(restore().is_err());
    let sealed=temp.join(format!("{id}.sealed"));
    let mut bytes=fs::read(&sealed).unwrap();
    bytes[10]^=1;
    fs::write(&sealed,bytes).unwrap();
    assert!(unpack(&temp,id).is_err());
    fs::remove_file(src).unwrap();fs::remove_file(sealed).unwrap();fs::remove_file(temp.join(format!("{id}.receipt"))).unwrap();fs::remove_dir(temp).unwrap();
 }
 #[test] fn category_limits(){
    let path=std::env::temp_dir().join(format!("satz-age-{}.log",std::process::id()));
    let file=fs::File::create_new(&path).unwrap();
    assert!(!eligible("old.log",&file.metadata().unwrap(),"temp-log"));
    file.set_modified(std::time::SystemTime::now()-std::time::Duration::from_secs(31*86400)).unwrap();
    drop(file);
    let meta=fs::metadata(&path).unwrap();
    assert!(eligible("old.log",&meta,"temp-log"));
    assert!(!eligible("old.log",&meta,"crash-dump"));
    assert!(eligible("old.dmp",&meta,"crash-dump"));
    assert!(!eligible("old.dmp",&meta,"cleanup"));
    fs::remove_file(path).unwrap();
 }
 #[test] fn names(){for name in ["..","folder/file","a:b","foo\\bar","a."]{assert!(!clean_name(name))}}
}
