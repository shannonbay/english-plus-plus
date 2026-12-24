# Builds epp.exe from compiler/, which is written in English++.
#
# An older epp.exe, the seed, compiles the first stage. The seed is downloaded
# once from the releases and must have the checksum below. The compiler in
# compiler/ may only use what the seed understands. To use a newer feature in
# the compiler, first release a version that has it, then change these lines.
$seedVersion = '0.4.0'
$seedHash = '5de88e65c5807f63b85b83c62615aee4a198682b219b11b9f9fb1f84cd099df4'

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Set-Location $PSScriptRoot
New-Item -ItemType Directory -Force build | Out-Null

function Test-Seed { (Test-Path $seed) -and (Get-FileHash $seed -Algorithm SHA256).Hash -eq $seedHash }

$seed = "build/seed-$seedVersion.exe"
if (-not (Test-Seed)) {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    $address = "https://github.com/shannonbay/english-plus-plus/releases/download/v$seedVersion/epp.exe"
    Invoke-WebRequest $address -OutFile $seed -UseBasicParsing
    if (-not (Test-Seed)) {
        Remove-Item $seed
        throw "The file from $address does not have the expected checksum"
    }
}

# Stage 1 has the new compiler's behavior but was made by the old one. Stage 2 is
# the new compiler made by itself, so it must be able to make itself again.
$compiler = $seed
foreach ($stage in 1..3) {
    & $compiler compiler/epp.epp "build/stage$stage.exe"
    if ($LASTEXITCODE -ne 0) { throw "Stage $stage failed" }
    $compiler = "build/stage$stage.exe"
}
if ((Get-FileHash build/stage2.exe).Hash -ne (Get-FileHash build/stage3.exe).Hash) {
    throw 'The compiler does not reproduce itself'
}
Copy-Item build/stage2.exe epp.exe -Force
Write-Host 'epp.exe is ready. Try: .\epp examples\tour.epp; .\examples\tour'
