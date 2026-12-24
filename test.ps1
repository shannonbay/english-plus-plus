# Tests epp.exe. Run build.ps1 first.
#
#   .\test.ps1            all tests
#   .\test.ps1 -Torture   the same, with a garbage collector that runs constantly
#                         and overwrites what it frees
#   .\test.ps1 -Accept    writes the .expected files that are missing
#
# tests/*.epp and examples/ must print their .expected file. Programs in
# tests/errors must not compile, and those in tests/failures must stop with an
# error. Their .expected files hold the whole message.
param([switch]$Torture, [switch]$Accept)

$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$utf8 = New-Object Text.UTF8Encoding $false
$problems = New-Object Collections.ArrayList
# The two kinds of run use their own folders, so they can run at the same time.
$folder = if ($Torture) { 'build/tests-torture' } else { 'build/tests' }
New-Item -ItemType Directory -Force $folder | Out-Null

function Read-Text([string]$path) { [IO.File]::ReadAllText("$PSScriptRoot/$path", $utf8).Replace("`r`n", "`n") }
function Write-Text([string]$path, [string]$text) { [IO.File]::WriteAllText("$PSScriptRoot/$path", $text, $utf8) }

function Start-Program([string]$file, [string]$arguments, [string]$text) {
    $info = New-Object Diagnostics.ProcessStartInfo "$PSScriptRoot/$file", $arguments
    $info.WorkingDirectory = $PSScriptRoot
    $info.UseShellExecute = $false
    $info.RedirectStandardInput = $info.RedirectStandardOutput = $info.RedirectStandardError = $true
    $info.StandardOutputEncoding = $info.StandardErrorEncoding = $utf8
    $process = [Diagnostics.Process]::Start($info)
    $run = @{ Process = $process; Output = $process.StandardOutput.ReadToEndAsync(); Error = $process.StandardError.ReadToEndAsync() }
    $bytes = $utf8.GetBytes($text)
    # A program that never reads its input may end first, which is fine.
    try { $process.StandardInput.BaseStream.Write($bytes, 0, $bytes.Length); $process.StandardInput.Close() } catch {}
    $run
}

function Wait-Program($run) {
    if (-not $run.Process.WaitForExit(120000)) { $run.Process.Kill(); return @{ Code = 'timeout'; Output = ''; Error = '' } }
    @{ Code = $run.Process.ExitCode; Output = $run.Output.Result.Replace("`r`n", "`n"); Error = $run.Error.Result.Replace("`r`n", "`n") }
}

# Starts a program for each case, a few at a time, and gives each result to the case.
function Invoke-All($cases, [scriptblock]$start, [string]$name) {
    for ($i = 0; $i -lt $cases.Count; $i += 6) {
        $group = @($cases[$i..([Math]::Min($i + 5, $cases.Count - 1))])
        $runs = @($group | ForEach-Object { & $start $_ })
        for ($j = 0; $j -lt $group.Count; $j++) { $group[$j][$name] = Wait-Program $runs[$j] }
    }
}

function Assert-Same($case, [string]$actual) {
    if (-not (Test-Path $case.Expected)) {
        if ($Accept) { Write-Text $case.Expected $actual; Write-Host "wrote $($case.Expected)" }
        else { [void]$problems.Add("$($case.Source): there is no $($case.Expected). Run test.ps1 -Accept to write it, and read it.") }
    } elseif ((Read-Text $case.Expected) -cne $actual) {
        [void]$problems.Add("$($case.Source): expected`n$(Read-Text $case.Expected)`nbut found`n$actual")
    }
}

$compiler = 'epp.exe'

# The compiler must be up to date, and must reproduce itself.
$self = Wait-Program (Start-Program $compiler "compiler/epp.epp $folder/self.exe" '')
if ($self.Code -ne 0) { throw $self.Error }
if ((Get-FileHash $folder/self.exe).Hash -ne (Get-FileHash epp.exe).Hash) { throw 'epp.exe is not what compiler/ makes. Run build.ps1 first.' }

if ($Torture) {
    # The runtime is part of the compiler, so a changed runtime needs two steps: the
    # first compiler puts it into programs, and the second runs on it as well.
    New-Item -ItemType Directory -Force build/torture | Out-Null
    Copy-Item compiler/*.epp build/torture
    $runtime = Read-Text 'compiler/runtime.epp'
    $changes = @(
        @('The raw-budget is 67108864.', 'The raw-budget is 65536.'),
        @('raw-budget becomes the maximum of used and 67108864.', 'raw-budget becomes the maximum of 65536 and (used divided by 4).'),
        @('If size is greater than 266240:', 'If size is greater than 8192:'),
        @("            If tag is not 0:`n                The raw-byte of place becomes 0.`n",
          "            If tag is not 0:`n                The raw-byte of place becomes 0.`n                For each poison from 1 to size divided by 8 minus 1:`n                    The raw-word of (cell plus poison times 8) becomes 1234567890123456789.`n"))
    foreach ($change in $changes) {
        if (-not $runtime.Contains($change[0])) { throw "The torture test must change this, but the runtime no longer has it: $($change[0])" }
        $runtime = $runtime.Replace($change[0], $change[1])
    }
    Write-Text 'build/torture/runtime.epp' $runtime.Replace('262144', '4096')
    foreach ($step in 1..2) {
        $made = Wait-Program (Start-Program $compiler "build/torture/epp.epp build/torture/epp$step.exe" '')
        if ($made.Code -ne 0) { throw "Torture step ${step}: $($made.Error)" }
        $compiler = "build/torture/epp$step.exe"
    }
}

$cases = @()
$guide = Read-Text 'docs/LANGUAGE.md'
foreach ($file in Get-ChildItem tests/*.epp) {
    if (Test-Path "tests/$($file.BaseName).in") {
        $cases += @{ Source = "tests/$($file.Name)"; Expected = "tests/$($file.BaseName).expected"; Input = Read-Text "tests/$($file.BaseName).in"; Code = 0 }
    }
}
foreach ($file in Get-ChildItem examples/*.epp) {
    $cases += @{ Source = "examples/$($file.Name)"; Expected = "tests/$($file.BaseName).expected"; Input = ''; Code = 0 }
}
foreach ($file in Get-ChildItem examples/guide/*.epp) {
    $source = "examples/guide/$($file.Name)"
    $cases += @{ Source = $source; Expected = "tests/guide/$($file.BaseName).expected"; Input = Read-Text "tests/guide/$($file.BaseName).in"; Code = 0 }
    if (-not $guide.Contains((Read-Text $source))) { [void]$problems.Add("docs/LANGUAGE.md must show $source as it is") }
}
foreach ($file in Get-ChildItem tests/failures/*.epp) {
    $cases += @{ Source = "tests/failures/$($file.Name)"; Expected = "tests/failures/$($file.BaseName).expected"; Input = ''; Code = 1 }
}
$mistakes = @(Get-ChildItem tests/errors/*.epp | ForEach-Object { @{ Source = "tests/errors/$($_.Name)"; Expected = "tests/errors/$($_.BaseName).expected" } })
$basics = $cases | Where-Object { $_.Source -eq 'tests/basics.epp' }
$basics.Code = 7
$basics.Arguments = 'x "y z" ""'
foreach ($case in $cases + $mistakes) { $case.Program = "$folder/" + ($case.Source -replace '[/\\]', '-' -replace '\.epp$', '.exe') }

Invoke-All ($cases + $mistakes) { param($case) Start-Program $compiler "$($case.Source) $($case.Program)" '' } 'Compiled'
$ready = @($cases | Where-Object { $_.Compiled.Code -eq 0 })
Invoke-All $ready { param($case) Start-Program $case.Program $case.Arguments $case.Input } 'Ran'

foreach ($case in $cases) {
    if (-not $case.Ran) { [void]$problems.Add("$($case.Source) does not compile: $($case.Compiled.Error)"); continue }
    if ($case.Ran.Code -ne $case.Code) { [void]$problems.Add("$($case.Source): exit code $($case.Ran.Code) instead of $($case.Code): $($case.Ran.Error)") }
    if ($case.Code -eq 1) { Assert-Same $case $case.Ran.Error } else { Assert-Same $case $case.Ran.Output }
}
foreach ($case in $mistakes) {
    if ($case.Compiled.Code -ne 1) { [void]$problems.Add("$($case.Source): the compiler ended with $($case.Compiled.Code) instead of 1") }
    Assert-Same $case $case.Compiled.Error
}

if ($problems.Count) {
    $problems | ForEach-Object { Write-Host $_`n }
    Write-Host "$($problems.Count) problems"
    exit 1
}
Write-Host "$($cases.Count) programs and $($mistakes.Count) mistakes are as expected"
