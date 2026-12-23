$m=Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory
if(!$m){throw 'Memory counters unavailable'}
[pscustomobject]@{
    AvailableMiB=$m.AvailableMBytes
    CacheMiB=[math]::Round($m.CacheBytes/1MB)
    CommittedMiB=[math]::Round($m.CommittedBytes/1MB)
    CommitLimitMiB=[math]::Round($m.CommitLimit/1MB)
    PageReadsPerSec=$m.PageReadsPersec
} | Format-List
'Cache is reusable. Compare repeated readings during the same workload before acting.'
Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor | Select-Object Name,PercentProcessorTime,PercentInterruptTime,PercentDPCTime | Format-Table
