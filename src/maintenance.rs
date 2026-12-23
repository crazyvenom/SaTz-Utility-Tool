use crate::{system::{self,Result},storage,confirm};
use std::{collections::BTreeMap,path::Path,os::windows::fs::MetadataExt};
pub fn map(root:&Path)->Result<String>{Ok(inventory(root)?.1)}
pub fn inventory(root:&Path)->Result<(Vec<(String,u64)>,String)>{
    let mut groups=BTreeMap::<String,u64>::new();
    let mut skipped=0;
    let mut seen=0;
    let mut total=0;
    if !root.is_dir() || root.symlink_metadata()?.file_attributes()&0x400!=0{return Err("Choose a regular folder".into())}
    for e in walkdir::WalkDir::new(root).max_depth(40).follow_links(false).into_iter()
        .filter_entry(|e|e.path().symlink_metadata().is_ok_and(|m|m.file_attributes()&0x400==0)){
        crate::scanner::check()?;
        if seen>=50000{break}
        let Ok(e)=e else{skipped+=1;continue};
        if !e.file_type().is_file(){continue}
        let Ok(m)=e.metadata() else{skipped+=1;continue};
        let group=if e.depth()==1{"Direct files".into()}else{e.path().strip_prefix(root)?.components().next().unwrap().as_os_str().to_string_lossy().to_string()};
        *groups.entry(group).or_default()+=m.len();total+=m.len();seen+=1;
    }
    let mut rows=groups.into_iter().collect::<Vec<_>>();
    rows.sort_by_key(|r|std::cmp::Reverse(r.1));
    let mut s=format!("{seen} files    {skipped} errors   •   Up to 50,000 files, depth 40, links excluded\n");
    for (group,n) in rows.iter().take(50){
        let share=*n as f64/total.max(1) as f64;
        s+=&format!("\n{}  {:.1}%    {:.1} MiB    {group}","█".repeat((share*24.).ceil() as usize),share*100.,*n as f64/1048576.);
    }
    Ok((rows,s))
}
pub fn run(action:&str)->Result<String>{
    match action{
        "Startup review"=>system::powershell(r#"
        Get-CimInstance Win32_StartupCommand | ForEach-Object {
            $raw=[Environment]::ExpandEnvironmentVariables($_.Command)
            $path=if($raw -match '^\s*"?([A-Za-z]:\\[^"]+?\.exe)(?:"|\s|$)'){$matches[1]}
            $state='Review command'
            if($path -and [IO.File]::Exists($path)){$state=(Get-AuthenticodeSignature -LiteralPath $path).Status.ToString()}
            elseif($path){$state='File missing or unavailable'}
            [pscustomobject]@{Name=$_.Name;Signature=$state;Location=$_.Location}
        } | Format-Table -AutoSize"#),
        "Network activity"=>system::powershell(r#"
        Get-NetTCPConnection -State Established | Group-Object OwningProcess | Sort-Object Count -Descending | ForEach-Object {
            $p=Get-Process -Id $_.Name -ErrorAction SilentlyContinue
            [pscustomobject]@{PID=$_.Name; Application=$p.ProcessName; EstablishedTCP=$_.Count}
        } | Format-Table -AutoSize"#),
        "Boot history"=>system::powershell(r#"Get-WinEvent -FilterHashtable @{LogName='Microsoft-Windows-Diagnostics-Performance/Operational';Id=100} -MaxEvents 10 | ForEach-Object {
        [pscustomobject]@{Boot=$_.TimeCreated;Seconds=([math]::Round($_.Properties[6].Value/1000,2))}} | Format-Table"#),
        "Privacy review"=>system::powershell(r#"
        $base='HKCU:\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore'
        'location','webcam','microphone','userAccountInformation','contacts' | ForEach-Object {
          $v=Get-ItemProperty -LiteralPath (Join-Path $base $_) -Name Value -ErrorAction SilentlyContinue
          [pscustomobject]@{Capability=$_;UserSetting=if($v){$v.Value}else{'System default'}}
        } | Format-Table"#),
        "Driver backup"=>{
            if !confirm("Export third-party driver packages to a new folder in Documents? Windows may require administrator privileges. Existing drivers will not be changed."){return Ok("Canceled".into())}
            let out=system::powershell(r#"
            $folder=Join-Path ([Environment]::GetFolderPath('MyDocuments')) ('SaTzCore-Drivers-'+[Guid]::NewGuid().ToString('N'))
            $null=New-Item -Path $folder -ItemType Directory
            & "$env:WINDIR\System32\pnputil.exe" /export-driver '*' $folder
            if($LASTEXITCODE -ne 0){throw "Driver export incomplete. Check permissions and $folder."}
            "Saved to $folder""#)?;
            storage::log("optimization","Driver export completed")?;
            Ok(out)
        },
        "Driver rollback"=>{system::command("mmc.exe").arg(system::dir().join("devmgmt.msc")).spawn()?;Ok("In Device Manager, open the device's Properties → Driver → Roll Back Driver. Windows disables this when no previous driver is available.".into())},
        "Verify Windows"|"Repair Windows"|"Restore point"=>{
            let (prompt,script)=match action{
                "Verify Windows"=>("Start the Windows system file verification check with UAC? This can take several minutes.",r#"$p=Start-Process -FilePath "$env:WINDIR\System32\sfc.exe" -ArgumentList '/verifyonly' -Verb RunAs -Wait -PassThru; "SFC returned $($p.ExitCode). See Windows\Logs\CBS\CBS.log for findings.""#),
                "Restore point"=>("Ask Windows to create a restore point? Requires System Protection and UAC.",r#"$p=Start-Process -FilePath "$PSHOME\powershell.exe" -Verb RunAs -ArgumentList '-NoProfile -NonInteractive -Command Checkpoint-Computer -Description SaTzCore -RestorePointType MODIFY_SETTINGS -ErrorAction Stop' -Wait -PassThru; if($p.ExitCode){throw 'Restore point failed'}; 'Check Restore points to verify creation. Windows can limit frequency.'"#),
                _=>("Run Windows DISM RestoreHealth under UAC? This may use Windows Update and repair system components. Back up important files first. This action cannot be undone by the app.",r#"$p=Start-Process -FilePath "$env:WINDIR\System32\dism.exe" -ArgumentList '/Online /Cleanup-Image /RestoreHealth' -Verb RunAs -Wait -PassThru; "DISM returned $($p.ExitCode). Review Windows\Logs\DISM\dism.log and run Verify Windows.""#)
            };
            if !confirm(prompt){return Ok("Canceled".into())}
            let report=system::powershell(script)?;
            storage::log("optimization",&format!("{action}   {report}"))?;
            Ok(report)
        }
        "Debloat review"=>system::powershell("Get-AppxPackage | Where-Object { -not $_.IsFramework -and -not $_.NonRemovable -and -not $_.IsResourcePackage } | Select-Object Name,Version,PublisherId | Sort-Object Name | Format-Table -AutoSize"),
        "Software updates"=>system::powershell(r#"$w=Join-Path $env:LOCALAPPDATA 'Microsoft\WindowsApps\winget.exe'; if(!(Test-Path $w)){throw 'Microsoft App Installer is unavailable'}; & $w upgrade --source winget --disable-interactivity; if($LASTEXITCODE -ne 0){throw "WinGet returned $LASTEXITCODE. Verify source availability."}"#),
        _=>Err("Unsupported maintenance action".into())
    }
}
fn software(id:&str,remove:bool)->Result<String>{
    let id=id.trim();
    if !valid_id(id){return Err("Enter an exact package ID such as VideoLAN.VLC. Use Software updates or the installed software list first.".into())}
    let label=if remove{"Uninstall"}else{"Upgrade"};
    if !confirm(&format!("{label} {id} using WinGet? The installer can request administrator permission. Save your work. This action may be irreversible.")){return Ok("Canceled".into())}
    let exe=std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Profile missing")?).join(r"Microsoft\WindowsApps\winget.exe");
    if !exe.is_file(){return Err("WinGet unavailable".into())}
    plan(id,&storage::journal()?,remove)?;
    let result=std::process::Command::new(exe).current_dir(system::dir()).args([if remove{"uninstall"}else{"upgrade"},"--id",id,"--exact","--source","winget","--interactive"]).status()?;
    let report=format!("{label} {id}   •   {result}");
    storage::log("optimization",&report)?;
    if !result.success(){return Err(report.into())}
    Ok(report)
}
fn valid_id(id:&str)->bool{
    id.len()<=100 && id.split('.').count()>=2 && id.split('.').all(|part|part.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric) && part.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'))) &&
    !["microsoft.","nvidia.","advancedmicrodevices.","riotgames.","intel.","amd.","realtek."].iter().any(|s|id.to_lowercase().starts_with(s))
}
#[cfg(test)] mod tests{
    #[test] fn exact_ids(){for id in ["","--id","a..b","x.y && z","Microsoft.Windows","NVIDIA.Tool"]{assert!(!super::valid_id(id))}
        assert!(super::valid_id("VideoLAN.VLC"));
    }
}

fn plan(ids:&str,db:&rusqlite::Connection,remove:bool)->Result<Vec<String>>{
    let mut batch:Vec<String>=Vec::new();
    for id in ids.split(',').map(str::trim){
        if !valid_id(id) || batch.len()>=10 || batch.iter().any(|s|s.eq_ignore_ascii_case(id)){
            return Err("Use up to ten distinct, supported package IDs separated by commas.".into())
        }
        if !remove && db.query_row("SELECT EXISTS(SELECT 1 FROM excluded_updates WHERE package=?)",[id],|r|r.get::<_,bool>(0))?{
            return Err(format!("{id} is excluded. No upgrades started.").into())
        }
        batch.push(id.into());
    }
    Ok(batch)
}
pub fn batch(ids:&str,remove:bool)->Result<String>{
    let db=storage::journal()?;
    let packages=plan(ids,&db,remove)?;
    let mut reports=Vec::new();
    for id in packages{
        match software(&id,remove){
            Ok(s) if s=="Canceled"=>{reports.push("Canceled. Remaining packages skipped.".into());break},
            Ok(s)=>reports.push(s),
            Err(e)=>{reports.push(format!("Stopped at {id}: {e}"));break}
        }
    }
    Ok(reports.join("\n"))
}
pub fn exclusions(name:&str,arg:&str)->Result<String>{
    let db=storage::journal()?;
    if name!="Update exclusions"{
        let id=arg.trim();
        if !valid_id(id){return Err("Enter a single supported package ID.".into())}
        if !confirm(&format!("{name} for {id} in SaTzCore? This does not change Windows Update.")){return Ok("Canceled".into())}
        db.execute(if name=="Exclude update"{"INSERT OR IGNORE INTO excluded_updates VALUES(?)"}else{"DELETE FROM excluded_updates WHERE package=?"},[id])?;
    }
    let mut q=db.prepare("SELECT package FROM excluded_updates ORDER BY package")?;
    let rows=q.query_map([],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(format!("{} exclusions for SaTzCore upgrades only. WinGet can still list them.\n{}",rows.len(),rows.join("\n")))
}
#[test] fn batch_protection(){
    let db=rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("../journal.sql")).unwrap();
    db.execute("INSERT INTO excluded_updates VALUES('Example.App')",[]).unwrap();
    for arg in ["Example.One,example.app","x.y,X.Y","x.y,","x.y, Microsoft.System"]{assert!(plan(arg,&db,false).is_err())}
    assert_eq!(plan("Example.One, Example.Two",&db,false).unwrap().len(),2);
}
