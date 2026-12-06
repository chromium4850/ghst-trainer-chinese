param(
    [Parameter(Mandatory=$true)][string]$Dll,
    [Parameter(Mandatory=$true)][string]$Output,
    [string]$Version = 'dev'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$dirty = git -C $root status --porcelain
if ($LASTEXITCODE -ne 0 -or $dirty) { throw 'Commit changes before packaging matching sources' }
$dllPath = (Resolve-Path $Dll).Path
if ($Version -notmatch '^[A-Za-z0-9._-]+$') { throw 'Invalid version' }
if (Test-Path $Output) { throw 'Output must be a new directory' }
New-Item -ItemType Directory -Path $Output | Out-Null
$out = (Resolve-Path $Output).Path
$package = Join-Path $out 'package'
New-Item -ItemType Directory -Path $package | Out-Null
Copy-Item $dllPath "$package/ghst-trainer.dll"
foreach ($file in @('README.md','README.zh-CN.md','LICENSE','NOTICE.md','THIRD_PARTY.md','LICENSE-pinyin.txt','ghst-trainer.example.ini','ghst-trainer-vehicles.example.txt')) {
    Copy-Item (Join-Path $root $file) $package
}
Copy-Item "$root/ghst-trainer.example.ini" "$package/ghst-trainer.ini"
$lines = Get-ChildItem $package -File | Sort-Object Name | ForEach-Object {
    '{0}  {1}' -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant(), $_.Name
}
$lines | Set-Content "$package/SHA256SUMS.txt" -Encoding ascii
$zip = Join-Path $out "ghst-trainer-chinese-$Version-windows-x64.zip"
Compress-Archive -Path "$package/*" -DestinationPath $zip
# Archive committed sources: release callers must build from a clean checkout.
$source = Join-Path $out "ghst-trainer-chinese-$Version-source.zip"
git -C $root archive --format=zip "--output=$source" HEAD
if ($LASTEXITCODE -ne 0) { throw 'Source archive failed' }
Get-ChildItem $out -Filter '*.zip' | Sort-Object Name | ForEach-Object {
    '{0}  {1}' -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant(), $_.Name
} | Set-Content "$out/SHA256SUMS.txt" -Encoding ascii
