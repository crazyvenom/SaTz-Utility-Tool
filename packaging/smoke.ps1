param([string]$Exe = 'target/release/satzcore.exe')
$ErrorActionPreference = "Stop"
$env:SLINT_BACKEND = "winit-software"
$app = Start-Process -FilePath $Exe -ArgumentList '--smoke-test' -PassThru
if (!$app.WaitForExit(45000)) {
    $app.Kill()
    throw 'Desktop smoke test timed out'
}
if ($app.ExitCode -ne 0) { throw "Desktop smoke test failed with $($app.ExitCode)" }
