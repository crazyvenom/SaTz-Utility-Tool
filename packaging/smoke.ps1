param([string]$Exe = 'target/release/satzcore.exe')
$ErrorActionPreference = "Stop"
$env:SLINT_BACKEND = "winit-software"
$checks = if ($Exe -match 'Portable') { '1.25/1920x1017' }
    elseif ($Exe -match 'SaTzCoreTest') { '1.5/1920x1017' }
    elseif ($Exe -match 'private-verified') { '1.0/1920x1017' }
    else { '1.0/1920x1017','1.0/1920x1080','1.0/1586x992','1.0/1240x790','1.0/1366x705','2.0/1920x1080' }
foreach($test in $checks){
    $env:SLINT_SCALE_FACTOR,$env:SATZ_SMOKE_SIZE=$test.Split('/')
    Write-Host "Verifying $test"
    $app = Start-Process -FilePath $Exe -ArgumentList '--smoke-test --layout-only' -PassThru
    if (!$app.WaitForExit(45000)) {
        $app.Kill()
        throw "Desktop smoke test timed out at $test"
    }
    if ($app.ExitCode -ne 0) { throw "Desktop smoke test failed at $test with $($app.ExitCode)" }
}

Remove-Item Env:SATZ_SMOKE_SIZE -ErrorAction SilentlyContinue
$env:SLINT_SCALE_FACTOR = if ($Exe -match 'Portable') {'1.25'} elseif ($Exe -match 'SaTzCoreTest') {'1.5'} else {'1.0'}
$app = Start-Process -FilePath $Exe -ArgumentList '--smoke-test' -PassThru
if (!$app.WaitForExit(45000)) {
    $app.Kill()
    throw 'Live Windows smoke test timed out'
}
if ($app.ExitCode -ne 0) { throw "Live desktop smoke test failed with $($app.ExitCode)" }
