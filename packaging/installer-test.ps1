$ErrorActionPreference = 'Stop'
$folder = Join-Path $env:RUNNER_TEMP ("SaTzCoreTest-" + [guid]::NewGuid().ToString())
$setup = Start-Process dist/SaTzCore-Setup.exe -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=`"$folder`"" -PassThru -Wait
if ($setup.ExitCode -ne 0) { throw "Setup failed $($setup.ExitCode)" }
./packaging/smoke.ps1 -Exe (Join-Path $folder SaTzCore.exe)
$remove = Start-Process (Join-Path $folder unins000.exe) -ArgumentList "/VERYSILENT /NORESTART" -PassThru -Wait
if ($remove.ExitCode -ne 0) { throw "Uninstall failed $($remove.ExitCode)" }
