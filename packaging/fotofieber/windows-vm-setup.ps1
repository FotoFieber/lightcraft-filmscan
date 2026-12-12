# One-time setup of a Windows machine for packaging\fotofieber\build-windows.ps1: git, PowerShell 7,
# the Visual Studio C++ Build Tools and Rust, all machine-wide. build-windows-vm.sh runs it in the
# test VM through the guest agent (as SYSTEM). What is already there is left alone.
# Installing the Build Tools accepts Microsoft's licence terms.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$Dl = 'C:\setup'
New-Item -ItemType Directory -Force -Path $Dl | Out-Null

function Get-File([string] $Url, [string] $Name) {
  $path = Join-Path $Dl $Name
  Write-Host "==> downloading $Url"
  Invoke-WebRequest -UseBasicParsing -Uri $Url -OutFile $path
  return $path
}
function Assert-Signed([string] $Path, [string] $Signer) {
  $sig = Get-AuthenticodeSignature $Path
  if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch $Signer) {
    throw "$Path : signature $($sig.Status), signer $($sig.SignerCertificate.Subject)"
  }
}
function Get-ReleaseAsset([string] $Repo, [string] $Pattern) {
  $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ 'User-Agent' = 'setup' }
  $asset = $release.assets | Where-Object { $_.name -match $Pattern } | Select-Object -First 1
  if (-not $asset) { throw "no asset $Pattern in $Repo" }
  return $asset
}
function Invoke-Installer([string] $Path, [string[]] $Arguments) {
  $p = Start-Process -FilePath $Path -ArgumentList $Arguments -Wait -PassThru
  # 3010: installed, a restart is wanted
  if ($p.ExitCode -ne 0 -and $p.ExitCode -ne 3010) { throw "$Path failed with exit code $($p.ExitCode)" }
}

if (-not (Test-Path 'C:\Program Files\Git\cmd\git.exe')) {
  $a = Get-ReleaseAsset 'git-for-windows/git' '^Git-[\d.]+-64-bit\.exe$'
  $f = Get-File $a.browser_download_url $a.name
  Assert-Signed $f 'Johannes Schindelin'
  Invoke-Installer $f @('/VERYSILENT', '/NORESTART', '/SUPPRESSMSGBOXES')
}
if (-not (Test-Path 'C:\Program Files\PowerShell\7\pwsh.exe')) {
  # (the ZIP: not every release has an MSI)
  $a = Get-ReleaseAsset 'PowerShell/PowerShell' '^PowerShell-[\d.]+-win-x64\.zip$'
  $f = Get-File $a.browser_download_url $a.name
  $unpacked = Join-Path $Dl 'pwsh'
  Remove-Item -Recurse -Force $unpacked -ErrorAction SilentlyContinue
  Expand-Archive -Path $f -DestinationPath $unpacked
  Assert-Signed (Join-Path $unpacked 'pwsh.exe') 'Microsoft Corporation'
  New-Item -ItemType Directory -Force -Path 'C:\Program Files\PowerShell' | Out-Null
  Move-Item $unpacked 'C:\Program Files\PowerShell\7'
}
$vswhere = 'C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe'
if (-not ((Test-Path $vswhere) -and (& $vswhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath))) {
  $f = Get-File 'https://aka.ms/vs/17/release/vs_BuildTools.exe' 'vs_BuildTools.exe'
  Assert-Signed $f 'Microsoft Corporation'
  Invoke-Installer $f @('--quiet', '--wait', '--norestart', '--nocache',
    '--add', 'Microsoft.VisualStudio.Workload.VCTools', '--includeRecommended')
}
if (-not (Test-Path 'C:\rust\cargo\bin\cargo.exe')) {
  [Environment]::SetEnvironmentVariable('RUSTUP_HOME', 'C:\rust\rustup', 'Machine')
  [Environment]::SetEnvironmentVariable('CARGO_HOME', 'C:\rust\cargo', 'Machine')
  $env:RUSTUP_HOME = 'C:\rust\rustup'
  $env:CARGO_HOME = 'C:\rust\cargo'
  $url = 'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe'
  $f = Get-File $url 'rustup-init.exe'
  $want = ((Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256").Content)
  if ($want -is [byte[]]) { $want = [Text.Encoding]::ASCII.GetString($want) }
  $want = ($want -split '\s+')[0]
  if ((Get-FileHash -Algorithm SHA256 $f).Hash -ne $want) { throw 'rustup-init.exe: wrong checksum' }
  Invoke-Installer $f @('-y', '--no-modify-path', '--profile', 'minimal', '--default-toolchain', 'stable')
}

Write-Output '==> installed:'
& 'C:\Program Files\Git\cmd\git.exe' --version
& 'C:\Program Files\PowerShell\7\pwsh.exe' --version
$env:RUSTUP_HOME = 'C:\rust\rustup'
& 'C:\rust\cargo\bin\cargo.exe' --version
& $vswhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
