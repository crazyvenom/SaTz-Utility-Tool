$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force dist/portable | Out-Null
Copy-Item target/release/satzcore.exe dist/portable/SaTzCore-Portable.exe
Copy-Item LICENSE dist/portable/
Copy-Item Cargo.lock dist/
New-Item -ItemType File -Force dist/portable/portable.flag | Out-Null
$compiler = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (!(Test-Path $compiler)) { throw 'Install Inno Setup 6 first' }
& $compiler packaging/setup.iss
if ($LASTEXITCODE) {throw 'Installer compilation failed'}
Get-FileHash dist/*.exe,dist/portable/*.exe | ForEach-Object { "$($_.Hash)  $(Split-Path -Leaf $_.Path)" } | Set-Content dist/SHA256.txt
