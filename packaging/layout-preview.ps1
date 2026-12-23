# Only the synthetic dashboard fixture from the hosted Windows runner.
$ErrorActionPreference='Stop'
$path=Join-Path $env:RUNNER_TEMP 'Dashboard-example.png'
if (!(Test-Path $path)) {return}
$base="https://api.github.com/repos/$env:GITHUB_REPOSITORY"
$headers=@{Authorization="Bearer $env:GH_TOKEN";Accept='application/vnd.github+json'}
$fixture=@{encoding='base64';content=[Convert]::ToBase64String([IO.File]::ReadAllBytes($path))}|ConvertTo-Json
$blob=Invoke-RestMethod "$base/git/blobs" -Headers $headers -Method Post -Body $fixture -ContentType application/json
$meta=@{context="Native UI fixture / $($blob.sha)";state='success';description='Sample dashboard rendering at 1920 x 1017';target_url="$base/git/blobs/$($blob.sha)"}|ConvertTo-Json
Invoke-RestMethod "$base/statuses/$env:GITHUB_SHA" -Headers $headers -Method Post -Body $meta -ContentType application/json | Out-Null
