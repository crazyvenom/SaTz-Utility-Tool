use std::{path::PathBuf,process::Command};
use std::os::windows::process::CommandExt;
pub type Result<T>=std::result::Result<T,Box<dyn std::error::Error>>;
pub fn dir()->PathBuf {
    let mut buf=[0u16;512];
    #[link(name="kernel32")]
    extern "system" {fn GetSystemDirectoryW(path:*mut u16,len:u32)->u32;}
    let len=unsafe{GetSystemDirectoryW(buf.as_mut_ptr(),buf.len() as u32)} as usize;
    assert!(len>0 && len<buf.len());
    PathBuf::from(String::from_utf16_lossy(&buf[..len]))
}
pub fn command(name:&str)->Command {
    let folder=dir();
    let base=if name=="explorer.exe"{folder.parent().expect("Windows directory")}else{folder.as_path()};
    let mut cmd=Command::new(base.join(name));
    cmd.current_dir(dir()).creation_flags(0x08000000);
    cmd
}
pub fn output(name:&str,args:&[&str])->Result<String>{
    let result=command(name).args(args).output()?;
    let text=String::from_utf8_lossy(&result.stdout);
    let err=String::from_utf8_lossy(&result.stderr);
    if !result.status.success(){return Err(format!("{} {} {}",result.status,text,err).into())}
    Ok(text.trim().to_owned())
}
pub fn powershell(script:&'static str)->Result<String>{
    let cmd=format!("$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.Encoding]::UTF8; & {{ {script} }} | Out-String -Width 135");
    output(r"WindowsPowerShell\v1.0\powershell.exe",&["-NoProfile","-NonInteractive","-Command",&cmd])
}
pub fn settings(uri:&'static str)->Result<String>{
    command("explorer.exe").arg(uri).spawn()?;
    Ok("Opened Windows settings. Review and apply changes there.".into())
}
pub fn query(action:&str)->Result<String>{
    match action {
        "GPU by process"=>powershell(include_str!("reports/gpu.ps1")),
        "Memory details"=>powershell(include_str!("reports/pressure.ps1")),
        "Packet test"=>if crate::confirm("Send ten ICMP echo requests to 1.1.1.1?"){powershell(include_str!("reports/packet.ps1"))}else{Ok("Canceled".into())},
        "Compare DNS"=>if crate::confirm("Query example.com via your default DNS, Cloudflare and Google? No settings change."){powershell(include_str!("reports/dns.ps1"))}else{Ok("Canceled".into())},
        "Startup entries"=>powershell("Get-CimInstance Win32_StartupCommand | Select Name,Location | Format-Table -AutoSize"),
        "Scheduled tasks"=>powershell("Get-ScheduledTask | Where-Object State -ne Disabled | Sort TaskName | Select TaskName, State | Format-Table -AutoSize"),
        "Services"=>powershell("Get-Service | Where-Object Status -eq Running | Sort DisplayName | Select DisplayName,StartType | Format-Table -AutoSize"),
        "Drivers"=>powershell("Get-CimInstance Win32_PnPSignedDriver | Where DeviceName | Sort DeviceName | Select DeviceName, DriverVersion,IsSigned, Manufacturer | Format-Table -AutoSize"),
        "Device problems"=>powershell("Get-CimInstance Win32_PnPEntity | Where ConfigManagerErrorCode -gt 0 | Select Name,ConfigManagerErrorCode | Format-Table"),
        "Software inventory"=>powershell(r#"Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue | Where DisplayName | Sort DisplayName | Select DisplayName,DisplayVersion,Publisher | Format-Table -AutoSize"#),
        "Store apps"=>powershell("Get-AppxPackage | Select Name, Version, NonRemovable | Sort Name | Format-Table -AutoSize"),
        "Drives"=>powershell("Get-Partition | Where-Object DriveLetter | Select DriveLetter,DiskNumber,PartitionNumber,Size | Format-Table; Get-Disk | Select Number,FriendlyName,BusType | Format-Table; Get-PhysicalDisk | Select FriendlyName,MediaType,BusType,HealthStatus,Size | Format-Table; Get-Volume | Where DriveLetter | Select DriveLetter,FileSystem,HealthStatus,SizeRemaining,Size | Format-Table"),
        "Drive health"=>powershell("Get-PhysicalDisk | Get-StorageReliabilityCounter | Select DeviceId,Temperature,Wear,ReadErrorsTotal,WriteErrorsTotal,PowerOnHours | Format-Table"),
        "System info"=>powershell("Get-CimInstance Win32_OperatingSystem | Select Caption,Version,BuildNumber,LastBootUpTime | Format-List; Get-CimInstance Win32_Processor | Select Name,NumberOfCores,NumberOfLogicalProcessors | Format-List; Get-CimInstance Win32_VideoController | Select Name,DriverVersion,CurrentRefreshRate | Format-List"),
        "Network"=>powershell("Get-NetAdapter | Select Name,Status,LinkSpeed | Format-Table; Get-NetAdapterStatistics | Select Name,ReceivedBytes,SentBytes,ReceivedPacketErrors,OutboundPacketErrors | Format-Table"),
        "Windows errors"=>powershell("Get-WinEvent -FilterHashtable @{LogName='System';Level=1,2} -MaxEvents 20 | Select TimeCreated,ProviderName,Id,Message | Format-List"),
        "App crashes"=>powershell("Get-WinEvent -FilterHashtable @{LogName='Application';Id=1000,1001} -MaxEvents 15 | Select TimeCreated,ProviderName,Id,Message | Format-List"),
        "Defender status"=>powershell("Get-MpComputerStatus | Select AntivirusEnabled,RealTimeProtectionEnabled,AntivirusSignatureLastUpdated,QuickScanEndTime,FullScanEndTime | Format-List"),
        "Threat history"=>powershell("Get-MpThreat | Select ThreatName,SeverityID,IsActive,DidThreatExecute | Format-Table"),
        "Restore points"=>powershell("Get-ComputerRestorePoint | Select SequenceNumber,Description,CreationTime | Format-Table"),
        "Power plans"=>output("powercfg.exe",&["/list"]),
        "Startup settings"=>settings("ms-settings:startupapps"),
        "Uninstall apps"=>settings("ms-settings:appsfeatures"),
        "Windows Update"=>settings("ms-settings:windowsupdate"),
        "Privacy controls"=>settings("ms-settings:privacy"),
        "Game settings"=>settings("ms-settings:gaming-gamemode"),
        "Graphics settings"=>settings("ms-settings:display-advancedgraphics"),
        "Network settings"=>settings("ms-settings:network-status"),
        "Storage settings"=>settings("ms-settings:storagesense"),
        "Windows Security"=>settings("windowsdefender:"),
        "Optimize drives"=>{command("dfrgui.exe").spawn()?;Ok("Windows Optimize Drives opened. Select the appropriate medium.".into())},
        "Power options"=>{command("control.exe").arg("powercfg.cpl").spawn()?;Ok("Power Options opened.".into())},
        _=>Err("No supported handler".into())
    }
}

pub fn updates()->Result<String>{
    let feed=output("curl.exe",&["-q","--max-time","6","-fsS","-A","SaTzCore","https://api.github.com/repos/crazyvenom/SaTz-Utility-Tool/releases?per_page=10"])?;
    let releases:Vec<serde_json::Value>=serde_json::from_str(&feed)?;
    let tag=releases.iter().find(|v|v["prerelease"]==false && v["draft"]==false).and_then(|v|v["tag_name"].as_str());
    Ok(match tag{
        None=>"No stable release published yet.".into(),
        Some(t)=>format!("Latest stable: {t}    Installed: {}",env!("CARGO_PKG_VERSION"))
    })
}

#[cfg(test)]
mod tests{
    #[test] fn windows_tools_are_resolved_from_system32(){
        assert!(super::dir().is_absolute());
        assert!(super::dir().join("powercfg.exe").is_file());
        assert!(super::dir().join(r"WindowsPowerShell\v1.0\powershell.exe").is_file());
        let answer=super::powershell("Write-Output 'SaTzCore'").unwrap();
        assert_eq!(answer,"SaTzCore");
    }
}

#[cfg(test)]
mod diagnostics_tests{
    #[test] fn resolve_shell(){
        let exe=super::command("explorer.exe");
        assert_eq!(std::path::Path::new(exe.get_program()).parent(),super::dir().parent());
    }
    #[test] fn exercise_memory_report(){
        let report=super::powershell(include_str!("reports/pressure.ps1")).unwrap();
        assert!(report.contains("CommittedMiB") && report.contains("PercentProcessorTime"),"{report}");
    }
    #[test] fn parse_diagnostics(){
        for script in [include_str!("reports/drivers.ps1"),include_str!("reports/dependencies.ps1"),include_str!("reports/rates.ps1"),include_str!("reports/crashes.ps1"),include_str!("reports/packet.ps1"),include_str!("reports/dns.ps1"),include_str!("reports/gpu.ps1"),include_str!("reports/pressure.ps1")]{
            let output=super::command(r"WindowsPowerShell\v1.0\powershell.exe")
                .env("SATZ_SCRIPT",script)
                .args(["-NoProfile","-NonInteractive","-Command","$ErrorActionPreference='Stop'; $null=[scriptblock]::Create($env:SATZ_SCRIPT)"]).output().unwrap();
            assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
        }
    }
}
