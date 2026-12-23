$service=New-Object -ComObject Microsoft.Update.Session
$search=$service.CreateUpdateSearcher()
$search.Online=$true
$found=$search.Search("IsInstalled=0 and IsHidden=0 and Type='Driver'")
if($found.ResultCode -ne 2){throw "Incomplete Windows Update search ($($found.ResultCode))."}
"$($found.Updates.Count) driver candidates from your configured Windows Update service. No package downloaded or installed."
foreach($u in $found.Updates){
    if($u.Type -eq 2){
        [pscustomobject]@{Title=$u.Title;Provider=$u.DriverProvider;Class=$u.DriverClass;Date=$u.DriverVerDate;Support=$u.SupportUrl} | Format-List
    }
}
"Review the device, provider and date against Drivers. Back up before using Windows Update. Skip firmware, BIOS and unrelated devices."
