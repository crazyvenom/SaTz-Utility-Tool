# The only release operation is creating an unpublished draft with tested assets.
$ErrorActionPreference='Stop'
if ($env:GITHUB_REPOSITORY -ne 'crazyvenom/SaTz-Utility-Tool' -or $env:GITHUB_REF -ne 'refs/heads/main' -or $env:GITHUB_EVENT_NAME -ne 'push') {throw 'Unexpected source'}
$sha=$env:GITHUB_SHA
$repo=$env:GITHUB_REPOSITORY
$api="https://api.github.com/repos/$repo"
$headers=@{Authorization="Bearer $env:GH_TOKEN";Accept='application/vnd.github+json'}
$tag="private-test-$($sha.Substring(0,12))"
if ((Invoke-RestMethod "$api/commits/main" -Headers $headers).sha -ne $sha){throw 'Newer commit detected'}
$bin='dist/SaTzCore.exe'
Copy-Item target/release/satzcore.exe $bin
if ((Get-FileHash $bin).Hash -ne (Get-FileHash dist/portable/SaTzCore-Portable.exe).Hash){throw 'Different binaries'}
# Explicit allowlist. Smoke-test databases are never copied.
Compress-Archive -LiteralPath @('dist/portable/SaTzCore-Portable.exe','dist/portable/portable.flag','dist/portable/LICENSE') -DestinationPath dist/SaTzCore-Portable.zip
Expand-Archive dist/SaTzCore-Portable.zip -DestinationPath dist/verify
if (!(Test-Path dist/verify/portable.flag) -or (Get-FileHash dist/verify/SaTzCore-Portable.exe).Hash -ne (Get-FileHash $bin).Hash){throw 'Portable archive mismatch'}
Copy-Item (Join-Path $env:RUNNER_TEMP 'Dashboard-example.png') dist/Dashboard-example.png
$files=@($bin,'dist/Dashboard-example.png','dist/SaTzCore-Setup.exe','dist/SaTzCore-Portable.zip','dist/Cargo.lock','LICENSE','PRIVATE_TEST.md')
$files | ForEach-Object { "$((Get-FileHash $_).Hash)  $(Split-Path -Leaf $_)" } | Set-Content dist/SHA256.txt -Encoding ascii
$files+='dist/SHA256.txt'
$payload=@{
    tag_name=$tag
    target_commitish=$sha
    name="SaTzCore 0.9.0-private.3 - Windows x64 test - $($sha.Substring(0,8))"
    draft=$true
    prerelease=$true
    body="Private test only. Do not publish this draft. Source $sha. Unsigned. Start with SaTzCore.exe as a standard user. See PRIVATE_TEST.md and verify SHA256.txt. No need to run the installer as well."
} | ConvertTo-Json
$draft=Invoke-RestMethod "$api/releases" -Headers $headers -Method Post -Body $payload -ContentType 'application/json'
if ($draft.draft -ne $true -or $draft.tag_name -ne $tag -or !$draft.id){throw 'Draft verification failed'}
foreach ($path in $files){
    $name=Split-Path -Leaf $path
    $url="https://uploads.github.com/repos/$repo/releases/$($draft.id)/assets?name=$name"
    $asset=Invoke-RestMethod $url -Headers $headers -Method Post -InFile (Resolve-Path $path).Path -ContentType application/octet-stream
    if($asset.state -ne 'uploaded' -or $asset.size -ne (Get-Item $path).Length){throw "Size mismatch $name"}
    if($asset.digest -and $asset.digest -ne "sha256:$((Get-FileHash $path).Hash)"){throw "SHA mismatch $name"}
}
$check=Invoke-RestMethod "$api/releases/$($draft.id)" -Headers $headers
if($check.draft -ne $true -or $check.assets.Count -ne $files.Count){throw 'Draft incomplete'}
"Private draft $($check.id) verified with $($check.assets.Count) files."
# Re-download through the release asset endpoint and verify against the tested EXE.
$binary=@($check.assets | Where-Object name -eq 'SaTzCore.exe')
if ($binary.Count -ne 1){throw 'Missing standalone asset'}
$assetHeaders=@{Authorization="Bearer $env:GH_TOKEN";Accept='application/octet-stream'}
$copy=Join-Path $env:RUNNER_TEMP 'private-verified.exe'
Invoke-WebRequest -Uri "$api/releases/assets/$($binary[0].id)" -Headers $assetHeaders -OutFile $copy
if ((Get-FileHash $copy).Hash -ne (Get-FileHash $bin).Hash){throw 'Remote checksum mismatch'}
./packaging/smoke.ps1 -Exe $copy
