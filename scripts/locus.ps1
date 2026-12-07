# Runs the Locus toolchain: $env:LOCUS if set, otherwise the Go build in the sibling locus repo.
#   .\scripts\locus.ps1 test locus\day01\day01.loc
#   .\scripts\locus.ps1 run locus\day01\day01.loc --part 2
#   $env:LOCUS = '..\locus\bin\rust\locus.exe'   # switch implementations
# Every diagnostic, failing test and runtime error is appended to .locus-log.jsonl (LOCUS_LOG, see
# ..\locus\spec\CLI.md); .\scripts\drafts.ps1 summarizes it into DRAFTS.md.
$exe = if ($env:LOCUS) { $env:LOCUS } else { Join-Path $PSScriptRoot '..\..\locus\bin\go\locus.exe' }
if (-not (Test-Path $exe)) {
    Write-Error "No locus binary at $exe. Build it with ..\locus\scripts\build.ps1 or set `$env:LOCUS."
    exit 2
}
$saved = $env:LOCUS_LOG
$env:LOCUS_LOG = Join-Path $PSScriptRoot '..\.locus-log.jsonl'
try {
    & $exe @args
    $code = $LASTEXITCODE
} finally {
    $env:LOCUS_LOG = $saved
}
exit $code
