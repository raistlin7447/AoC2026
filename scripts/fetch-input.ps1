# Downloads your Advent of Code input for a day into locus/dayNN/dayNN_input.txt.
# Needs your session cookie in $env:AOC_SESSION (from the browser's adventofcode.com cookies).
# AoC asks automated tools to identify themselves; set $env:AOC_USER_AGENT to something that
# includes your contact details, for example "locus-aoc by you@example.com".
param(
    [Parameter(Mandatory = $true)][int]$Day,
    [int]$Year = 2026
)
if (-not $env:AOC_SESSION) {
    Write-Error 'Set $env:AOC_SESSION to your adventofcode.com session cookie first.'
    exit 1
}
$agent = if ($env:AOC_USER_AGENT) { $env:AOC_USER_AGENT } else { 'locus-aoc-input-fetcher' }
$dd = 'day{0:D2}' -f $Day
$dir = Join-Path $PSScriptRoot "..\locus\$dd"
New-Item -ItemType Directory -Force $dir | Out-Null
$out = Join-Path $dir "$($dd)_input.txt"
if (Test-Path $out) {
    Write-Host "$out already exists"
    exit 0
}
$session = New-Object Microsoft.PowerShell.Commands.WebRequestSession
$session.Cookies.Add((New-Object System.Net.Cookie('session', $env:AOC_SESSION, '/', '.adventofcode.com')))
Invoke-WebRequest -Uri "https://adventofcode.com/$Year/day/$Day/input" -WebSession $session `
    -UserAgent $agent -OutFile $out
Write-Host "saved $out"
