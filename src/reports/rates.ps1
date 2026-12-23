$baseline=@{}
Get-NetAdapterStatistics | ForEach-Object {$baseline[$_.Name]=$_}
$clock=[Diagnostics.Stopwatch]::StartNew()
Start-Sleep -Seconds 2
$end=Get-NetAdapterStatistics
$seconds=$clock.Elapsed.TotalSeconds
$end | ForEach-Object {
    $b=$baseline[$_.Name]
    if($b -and $_.ReceivedBytes -ge $b.ReceivedBytes -and $_.SentBytes -ge $b.SentBytes){
        [pscustomobject]@{Adapter=$_.Name;ReceiveMbps=[Math]::Round(8*($_.ReceivedBytes-$b.ReceivedBytes)/$seconds/1000000,3);SendMbps=[Math]::Round(8*($_.SentBytes-$b.SentBytes)/$seconds/1000000,3)}
    }
} | Format-Table -AutoSize
"These are adapter totals. Use App traffic to inspect per-process transfer rates in Resource Monitor's Network tab."
