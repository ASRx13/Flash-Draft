param([switch]$SelfTest,[switch]$Installer,[string]$Compiler)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$output = Join-Path $PSScriptRoot 'Build'
$cargoDir = Join-Path $output 'cargo'
$package = Join-Path $output 'windows'
$previews = Join-Path $output 'previews'
New-Item -ItemType Directory -Path $package -Force | Out-Null
cargo test --locked --release --target-dir $cargoDir -j 6
if ($LASTEXITCODE) {throw 'Rust tests failed'}
cargo build --locked --release --target-dir $cargoDir -j 6
if ($LASTEXITCODE) {throw 'Build failed'}
$exe = Join-Path $cargoDir 'release\flash-draft.exe'
if ($SelfTest) {
    $capture = Join-Path $cargoDir 'release\.preview'
    $start = Get-Date
    $run = Start-Process -FilePath $exe -ArgumentList '--self-test' -WindowStyle Hidden -PassThru
    if (!$run.WaitForExit(45000)) {throw 'Window test timed out'}
    $result = Get-Item -LiteralPath (Join-Path $capture 'result.txt')
    if ($run.ExitCode -ne 0 -or $result.LastWriteTime -lt $start -or (Get-Content -LiteralPath $result.FullName -Raw) -ne 'PASS') {throw 'Window test failed'}
    Write-Output 'Windows preview and editing test passed'
    New-Item -ItemType Directory -Path $previews -Force | Out-Null
    foreach ($view in 'Welcome','Tutorial','Start','Preferences','Script','Preview','Cards','Beats','Reports','Revisions','Collaborate') {
        $image = Get-Item -LiteralPath (Join-Path $capture "$view.png")
        if ($image.LastWriteTime -lt $start) {throw "Stale preview $view"}
        Copy-Item -LiteralPath $image.FullName -Destination $previews
    }
}
$app = Join-Path $package 'Flash Draft.exe'
Copy-Item -LiteralPath $exe -Destination $app
Compress-Archive -LiteralPath $app,'README.md','LICENSE','docs' -DestinationPath (Join-Path $package 'Flash-Draft-Windows-x64.zip') -Force
$version = (Get-Item -LiteralPath $app).VersionInfo.ProductVersion
if ($version -notmatch '^\d+\.\d+\.\d+$') {throw "Invalid release version $version"}
$artifacts = @($app, (Join-Path $package 'Flash-Draft-Windows-x64.zip'))
if ($Installer) {
    if (!$Compiler) {
        $Compiler = @(
            (Join-Path $PSScriptRoot '.local\InnoSetup7\ISCC.exe')
            (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
            "$env:ProgramFiles\Inno Setup 7\ISCC.exe"
            "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
        ) | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
    }
    if (!$Compiler) {throw 'Specify the path to ISCC.exe using -Compiler.'}
    $badge = Get-ChildItem -Path "$cargoDir\release\build\flash-draft*\*\out\flash.ico","$cargoDir\release\build\flash-draft*\out\flash.ico" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if (!$badge) {throw 'Missing application icon'}
    & $Compiler /Qp "/DAppVersion=$version" "/DPackage=$package" "/DBadge=$($badge.FullName)" 'installer\FlashDraft.iss'
    if ($LASTEXITCODE) {throw 'Setup compilation failed'}
    $artifacts += Join-Path $package "Flash-Draft-$version-Setup-x64.exe"
}
$artifacts | ForEach-Object {
    $file = Get-FileHash -LiteralPath $_ -Algorithm SHA256
    "$($file.Hash.ToLowerInvariant())  $(Split-Path -Leaf $_)"
} | Set-Content -LiteralPath (Join-Path $package 'SHA256SUMS.txt') -Encoding ASCII
