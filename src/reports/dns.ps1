"Three A lookups of example.com per resolver. Cache effects apply. Adapter settings unchanged."
foreach($endpoint in @('Default','1.1.1.1','8.8.8.8')){
    $settings=@{Name='example.com';Type='A';DnsOnly=$true;NoHostsFile=$true;QuickTimeout=$true;ErrorAction='Stop'}
    if($endpoint -ne 'Default'){$settings.Server=$endpoint}
    $times=@()
    for($i=0;$i -lt 3;$i++){
        try {
            $clock=[Diagnostics.Stopwatch]::StartNew()
            $ans=Resolve-DnsName @settings
            if($ans){$times+=$clock.Elapsed.TotalMilliseconds}
        } catch {continue}
    }
    if($times.Count){"{0}    {1}/3    mean {2:N1} ms" -f $endpoint,$times.Count,(($times|Measure-Object -Average).Average)}
    else{"$endpoint unavailable"}
}
