$packages=@(Get-AppxPackage)
$users=@{}
foreach($app in $packages){
    foreach($dependency in $app.Dependencies){
        if($dependency.Name){$users[$dependency.Name]+= @($app.Name)}
    }
}
'Current user Store packages. An empty reverse dependency list does not establish safe removal.'
$packages | Sort-Object Name | ForEach-Object {
    $reason=if($_.IsFramework -or $_.NonRemovable -or $_.IsResourcePackage){'System or shared'}elseif($users[$_.Name]){'In use'}else{'Review only'}
    [pscustomobject]@{Package=$_.Name;Status=$reason;RequiredBy=($users[$_.Name] -join ', ')}
} | Format-Table -Wrap
