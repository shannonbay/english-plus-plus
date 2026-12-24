# Builds epp.exe: Rust compiles the English++ compiler, which then compiles itself.
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
New-Item -ItemType Directory -Force build | Out-Null

function Invoke-Step([string]$program, [string[]]$arguments) {
    & $program @arguments
    if ($LASTEXITCODE -ne 0) { throw "$program failed" }
}

Invoke-Step cargo @('build', '--release', '--quiet', '--manifest-path', 'bootstrap/Cargo.toml')
Invoke-Step 'bootstrap/target/release/epp.exe' @('compiler/epp.epp', 'build/stage1.exe')
Invoke-Step 'build/stage1.exe' @('compiler/epp.epp', 'build/stage2.exe')
if ((Get-FileHash build/stage1.exe).Hash -ne (Get-FileHash build/stage2.exe).Hash) {
    throw 'The two compilers disagree about compiler/epp.epp'
}
Copy-Item build/stage2.exe epp.exe -Force
Write-Host 'epp.exe is ready. Try: .\epp examples\tour.epp; .\examples\tour'
