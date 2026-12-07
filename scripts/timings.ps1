# Measures how long each day's solution takes and records it in timings.csv and TIMINGS.md.
#   .\scripts\timings.ps1            # every day that has an input file
#   .\scripts\timings.ps1 -Day 3     # just day 3 (or -Day 1,2)
#   .\scripts\timings.ps1 -Runs 11   # more runs for steadier numbers
#
# Each day runs -Runs times. The median is recorded for each part (time inside part1/part2 as
# reported by `locus run --json`) and for the whole process (start-up, compile and both parts).
# Rows are kept per day and implementation, so a Rust build ($env:LOCUS) adds rows beside Go's.
# Days without an input file on this machine keep their previous rows.
param(
    [int[]]$Day = @(),
    [int]$Runs = 5
)

$root = Resolve-Path (Join-Path $PSScriptRoot '..')
$exe = if ($env:LOCUS) { $env:LOCUS } else { Join-Path $root '..\locus\bin\go\locus.exe' }
if (-not (Test-Path $exe)) {
    Write-Error "No locus binary at $exe. Build it with ..\locus\scripts\build.ps1 or set `$env:LOCUS."
    exit 2
}
$exe = (Resolve-Path $exe).Path
# "locus 0.1.0 (go)" -> "go 0.1.0"
$ver = (& $exe version)
$impl = if ($ver -match '^locus (\S+) \((\S+)\)') { "$($Matches[2]) $($Matches[1])" } else { $ver }

$csv = Join-Path $root 'timings.csv'
$rows = @()
if (Test-Path $csv) { $rows = @(Import-Csv $csv) }

function Get-Median([double[]]$xs) {
    $s = $xs | Sort-Object
    $n = $s.Count
    if ($n -eq 0) { return $null }
    if ($n % 2 -eq 1) { return $s[($n - 1) / 2] }
    return ($s[$n / 2 - 1] + $s[$n / 2]) / 2
}

$days = Get-ChildItem (Join-Path $root 'locus') -Directory | Where-Object { $_.Name -match '^day(\d\d)$' }
foreach ($d in $days) {
    $n = [int]($d.Name.Substring(3))
    if ($Day.Count -gt 0 -and $Day -notcontains $n) { continue }
    $src = Join-Path $d.FullName "$($d.Name).loc"
    $input = Join-Path $d.FullName "$($d.Name)_input.txt"
    if (-not (Test-Path $src) -or -not (Test-Path $input)) {
        Write-Host "$($d.Name): skipped (no solution or no input)"
        continue
    }
    $p1 = @(); $p2 = @(); $whole = @()
    $failed = $false
    for ($i = 0; $i -lt $Runs; $i++) {
        $sw = [Diagnostics.Stopwatch]::StartNew()
        $out = & $exe run --json $src 2>$null
        $sw.Stop()
        if ($LASTEXITCODE -ne 0) { $failed = $true; break }
        $whole += $sw.Elapsed.TotalMilliseconds
        foreach ($line in $out) {
            if (-not $line.StartsWith('{')) { continue }
            $j = $line | ConvertFrom-Json
            if ($j.kind -ne 'answer') { continue }
            if ($j.part -eq 1) { $p1 += [double]$j.ms } else { $p2 += [double]$j.ms }
        }
    }
    if ($failed) {
        Write-Warning "$($d.Name): locus run failed; run it directly to see the error"
        continue
    }
    $row = [pscustomobject]@{
        day            = $n
        implementation = $impl
        part1_ms       = if ($p1.Count) { [math]::Round((Get-Median $p1), 3) } else { '' }
        part2_ms       = if ($p2.Count) { [math]::Round((Get-Median $p2), 3) } else { '' }
        whole_run_ms   = [math]::Round((Get-Median $whole), 1)
        runs           = $Runs
        measured       = (Get-Date -Format 'yyyy-MM-dd')
    }
    $rows = @($rows | Where-Object { -not ([int]$_.day -eq $n -and $_.implementation -eq $impl) }) + $row
    Write-Host ("{0}: part 1 {1} ms, part 2 {2} ms, whole run {3} ms" -f $d.Name, $row.part1_ms, $row.part2_ms,
        $row.whole_run_ms)
}

$rows = @($rows | Sort-Object { [int]$_.day }, implementation)
$rows | Export-Csv $csv -NoTypeInformation

function Format-Ms($v) {
    if ($null -eq $v -or "$v" -eq '') { return '-' }
    $ms = [double]$v
    if ($ms -ge 1000) { return '{0:N2} s' -f ($ms / 1000) }
    if ($ms -ge 10) { return '{0:N0} ms' -f $ms }
    return '{0:N2} ms' -f $ms
}

$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name.Trim()
$md = @(
    '# Timings',
    '',
    'Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.',
    'Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full',
    '`locus run` process: start-up, compiling the file, reading the input and both parts.',
    '',
    "Machine: $cpu. Default mode (contracts and runtime checks on).",
    '',
    '| Day | Part 1 | Part 2 | Whole run | Implementation | Measured |',
    '| ---: | ---: | ---: | ---: | --- | --- |'
)
foreach ($r in $rows) {
    $md += "| $($r.day) | $(Format-Ms $r.part1_ms) | $(Format-Ms $r.part2_ms) | $(Format-Ms $r.whole_run_ms) | " +
        "$($r.implementation) | $($r.measured) |"
}
$md | Set-Content -Encoding ascii (Join-Path $root 'TIMINGS.md')
Write-Host "updated timings.csv and TIMINGS.md"
