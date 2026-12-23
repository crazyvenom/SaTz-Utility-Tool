$events=Get-WinEvent -FilterHashtable @{LogName='Application';Id=1000;StartTime=(Get-Date).AddDays(-14)} -MaxEvents 500 -ErrorAction Stop
'Application errors in the past 14 days, up to 500 events. Frequency alone does not establish cause.'
$events | Where-Object {$_.ProviderName -eq 'Application Error' -and $_.Properties.Count -gt 3} | Group-Object { "$($_.Properties[0].Value) / $($_.Properties[3].Value)" } | Sort-Object Count -Descending | Select-Object -First 20 Count,Name,@{Name='Last';Expression={$_.Group[0].TimeCreated}} | Format-Table -Wrap
