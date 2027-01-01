# Fetch a pinned portable compiler only when requested by the release job.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$dir = Join-Path $root 'Build\tools\InnoSetup7'
$file = Join-Path $root 'Build\tools\innosetup-7.1.1-x64.exe'
New-Item -ItemType Directory -Path $dir -Force | Out-Null
$uri = 'https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe'
Invoke-WebRequest -Uri $uri -OutFile $file -UseBasicParsing
if ((Get-FileHash -LiteralPath $file).Hash -ne '8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0') {
    throw 'Inno Setup package hash mismatch'
}
if ((Get-AuthenticodeSignature -LiteralPath $file).Status -ne 'Valid') {throw 'Invalid compiler signature'}
$arguments = "/PORTABLE=1 /CURRENTUSER /VERYSILENT /SP- /NORESTART /SUPPRESSMSGBOXES /NOICONS /DIR=""$dir"""
$proc = Start-Process -FilePath $file -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru
if ($proc.ExitCode) {throw "Compiler setup failed with exit code $($proc.ExitCode)"}
(Get-Item -LiteralPath "$dir\ISCC.exe").FullName
