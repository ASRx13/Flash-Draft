# Install only into a new test directory, on a profile without Flash Draft installed.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$package = Join-Path $root 'Build\windows'
$app = Get-Item -LiteralPath (Join-Path $package 'Flash Draft.exe')
$version = $app.VersionInfo.ProductVersion
$setup = Get-Item -LiteralPath (Join-Path $package "Flash-Draft-$version-Setup-x64.exe")
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{9149A687-B8ED-4DFA-A92E-488F2A33BBA1}_is1'
if ((Test-Path -LiteralPath $key) -or (Test-Path -LiteralPath "$env:LOCALAPPDATA\Programs\Flash Draft") -or (Get-Process -Name 'Flash Draft' -ErrorAction SilentlyContinue)) {
    throw 'Use an isolated Windows account without an existing installation or active editor.'
}
$dir = Join-Path $root ('Build\setup-test-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $dir | Out-Null
$target = Join-Path $dir 'Flash Draft'
$installed = Join-Path $target 'Flash Draft.exe'
$uninstaller = Join-Path $target 'unins000.exe'
$sentinel = Join-Path $target 'Keep this.flash'
function Invoke-SetupTestProcess([string]$File, [string]$Arguments) {
    $process = Start-Process -FilePath $File -ArgumentList $Arguments -WindowStyle Hidden -PassThru
    if (!$process.WaitForExit(90000)) {throw "Test timed out for $File"}
    if ($process.ExitCode -ne 0) {throw "$File exited with $($process.ExitCode)"}
}
$flags = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
$expected = (Get-FileHash -LiteralPath $app.FullName).Hash
try {
    foreach ($stage in 'install','reinstall') {
        Invoke-SetupTestProcess $setup.FullName "$flags /NOICONS /TASKS="""" /DIR=""$target"" /LOG=""$dir\$stage.log"""
        if ((Get-FileHash -LiteralPath $installed).Hash -ne $expected) {throw 'Installed executable differs from release'}
        if ((Get-FileHash -LiteralPath (Join-Path $target 'THIRD_PARTY_NOTICES.md')).Hash -ne (Get-FileHash -LiteralPath (Join-Path $root 'THIRD_PARTY_NOTICES.md')).Hash) {throw 'Dependency notices missing or stale'}
        $entry=Get-ItemProperty -LiteralPath $key
        if ($entry.DisplayVersion -ne $version -or $entry.InstallLocation.TrimEnd('\') -ne $target) {throw 'Wrong registration'}
        if ($stage -eq 'install') {Set-Content -LiteralPath $sentinel -Value 'keep' -Encoding ASCII}
        Write-Output "$stage OK"
    }
    Invoke-SetupTestProcess $installed '--self-test'
    if ((Get-Content -LiteralPath (Join-Path $target '.preview\result.txt') -Raw) -ne 'PASS') {throw 'Installed editor failed'}
    Write-Output 'Installed editor OK'
} finally {
    if (Test-Path -LiteralPath $uninstaller) {
        Invoke-SetupTestProcess $uninstaller "$flags /LOG=""$dir\uninstall.log"""
    }
}
if ((Test-Path -LiteralPath $installed) -or (Test-Path -LiteralPath $key)) {throw 'Uninstall left application or registration'}
if ((Get-Content -LiteralPath $sentinel) -ne 'keep') {throw 'Uninstall removed user data'}
Write-Output "Uninstall and document preservation OK. Test output in $dir"
