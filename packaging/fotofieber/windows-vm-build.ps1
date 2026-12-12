# The guest half of build-windows-vm.sh: takes the commit from the bundle on the shared drive into
# C:\src\lightcraft (its target\ stays there, so later builds are quick), runs build-windows.ps1 and
# copies the ZIP back to the share. Runs under PowerShell 7 in the test VM.
param([Parameter(Mandatory)] [string] $Commit)
$ErrorActionPreference = 'Stop'
$env:RUSTUP_HOME = 'C:\rust\rustup'
$env:CARGO_HOME = 'C:\rust\cargo'
$env:PATH = "C:\rust\cargo\bin;C:\Program Files\Git\cmd;$env:PATH"
$Src = 'C:\src\lightcraft'
$Bundle = 'Z:\windows-build\source.bundle'
$Out = 'Z:\windows-test'

function Invoke-Git { git @args; if ($LASTEXITCODE -ne 0) { throw "git $args failed" } }

if (-not (Test-Path "$Src\.git")) { Invoke-Git init -q $Src }
Invoke-Git -C $Src fetch -q $Bundle HEAD
Invoke-Git -C $Src checkout -q --force --detach $Commit

Remove-Item -Recurse -Force "$Src\dist" -ErrorAction SilentlyContinue
# (cargo looks for the workspace from the current folder)
Set-Location $Src
& "$Src\packaging\fotofieber\build-windows.ps1"
New-Item -ItemType Directory -Force -Path $Out | Out-Null
Copy-Item "$Src\dist\fotofieber\*-windows-x64.zip", "$Src\dist\fotofieber\BUILT_FROM-windows" $Out -Force
Get-ChildItem $Out | Format-Table Name, Length
