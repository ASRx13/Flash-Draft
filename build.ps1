param([switch]$SelfTest)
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
    foreach ($view in 'Welcome','Tutorial','Start','Preferences','Script','Preview','Cards','Beats','Reports','Revisions') {
        Copy-Item -LiteralPath (Join-Path $capture "$view.png") -Destination $previews
    }
}
$app = Join-Path $package 'Flash Draft.exe'
Copy-Item -LiteralPath $exe -Destination $app
Compress-Archive -LiteralPath $app,'README.md','LICENSE','docs' -DestinationPath (Join-Path $package 'Flash-Draft-Windows-x64.zip') -Force
