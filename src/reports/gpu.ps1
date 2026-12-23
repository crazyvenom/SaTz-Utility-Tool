"Highest reported GPU engine usage by PID. Engines can overlap."
$engines=Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine | Where-Object {$_.UtilizationPercentage -gt 0 -and $_.Name -match '^pid_[0-9]+_'}
if(!$engines){'No active engines reported.';return}
$engines | Group-Object {$_.Name.Split('_')[1]} | ForEach-Object {
    $item=$_.Group | Sort-Object UtilizationPercentage -Descending | Select-Object -First 1
    $app=Get-Process -Id ([int]$_.Name) -ErrorAction SilentlyContinue
    [pscustomobject]@{PID=$_.Name;Process=$app.ProcessName;Engine=($item.Name -split 'engtype_')[-1];PeakEnginePercent=$item.UtilizationPercentage}
} | Sort-Object PeakEnginePercent -Descending | Format-Table -AutoSize
