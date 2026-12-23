$client=New-Object System.Net.NetworkInformation.Ping
$times=@()
try {
    for($i=0;$i -lt 10;$i++){
        try {
            $reply=$client.Send('1.1.1.1',1000)
            if($reply.Status -eq 'Success'){$times+=$reply.RoundtripTime}
        } catch { Write-Output $_.Exception.Message }
        Start-Sleep -Milliseconds 150
    }
} finally { $client.Dispose() }
"ICMP to 1.1.1.1  •  $($times.Count)/10 replies  •  $((10-$times.Count)*10)% unanswered"
"Filtering or rate limits can cause missing replies. This does not measure game packets."
if($times.Count -gt 1){
    $delta=0
    for($i=1;$i -lt $times.Count;$i++){$delta+=[Math]::Abs($times[$i]-$times[$i-1])}
    "Mean RTT {0:N1} ms    Mean successive difference {1:N1} ms" -f (($times|Measure-Object -Average).Average),($delta/($times.Count-1))
}
