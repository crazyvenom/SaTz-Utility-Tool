$os=Get-CimInstance Win32_OperatingSystem
"Windows   $($os.Caption)   Build $($os.BuildNumber)"
Get-CimInstance Win32_Processor | ForEach-Object {"CPU   $($_.Name)   $($_.NumberOfLogicalProcessors) logical processors"}
Get-CimInstance Win32_VideoController | ForEach-Object {
    "Graphics   $($_.Name)   Driver $($_.DriverVersion)"
    if($_.CurrentRefreshRate -gt 1){"Desktop refresh   $($_.CurrentRefreshRate) Hz"}
}
$modules=@(Get-CimInstance Win32_PhysicalMemory)
if($modules.Count){
    "Memory modules   $($modules.Count)"
    $modules | Where-Object ConfiguredClockSpeed | Group-Object ConfiguredClockSpeed | ForEach-Object {"Configured speed   $($_.Count) x $($_.Name) (SMBIOS)"}
}
