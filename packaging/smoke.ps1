param([string]$Exe = 'target/release/satzcore.exe')
$ErrorActionPreference = "Stop"
$env:SLINT_BACKEND = "winit-software"
$env:SLINT_SCALE_FACTOR = if ($Exe -match 'Portable') {'1.25'} elseif ($Exe -match 'SaTzCoreTest') {'1.5'} else {'1.0'}
$app = Start-Process -FilePath $Exe -ArgumentList '--smoke-test' -PassThru
if (!$app.WaitForExit(45000)) {
    $app.Kill()
    throw 'Desktop smoke test timed out'
}
if ($app.ExitCode -ne 0) { throw "Desktop smoke test failed with $($app.ExitCode)" }
