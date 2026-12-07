# Downloads your Advent of Code input for a day into locus/dayNN/dayNN_input.txt.
#   .\scripts\fetch-input.ps1 6
#
# The session cookie comes from Windows Credential Manager, as the generic credential
# "adventofcode-session". Save it once in your own terminal (cmdkey prompts for the value, so it stays
# out of your shell history; paste the `session` cookie from your browser's adventofcode.com cookies):
#   cmdkey /generic:adventofcode-session /user:aoc /pass
# Replace it the same way when it expires, or remove it with `cmdkey /delete:adventofcode-session`.
# $env:AOC_SESSION still works when no credential is saved.
#
# This script never prints the cookie or a response body, so Claude may run it. AoC asks automated
# tools to identify themselves; set $env:AOC_USER_AGENT to something with your contact details.
param(
    [Parameter(Mandatory = $true)][int]$Day,
    [int]$Year = 2026
)

$target = 'adventofcode-session'

# Reads a generic credential's secret from Credential Manager, or returns $null when there is none.
function Get-StoredSecret([string]$Name) {
    if (-not ('AocCred' -as [type])) {
        Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class AocCred {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct CREDENTIAL {
        public int Flags; public int Type; public string TargetName; public string Comment;
        public long LastWritten; public int CredentialBlobSize; public IntPtr CredentialBlob;
        public int Persist; public int AttributeCount; public IntPtr Attributes;
        public string TargetAlias; public string UserName;
    }
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CredRead(string target, int type, int flags, out IntPtr cred);
    [DllImport("advapi32.dll")]
    static extern void CredFree(IntPtr cred);
    public static string Read(string target) {
        IntPtr p;
        if (!CredRead(target, 1 /* CRED_TYPE_GENERIC */, 0, out p)) return null;
        try {
            var c = (CREDENTIAL)Marshal.PtrToStructure(p, typeof(CREDENTIAL));
            if (c.CredentialBlobSize == 0) return null;
            return Marshal.PtrToStringUni(c.CredentialBlob, c.CredentialBlobSize / 2);
        } finally { CredFree(p); }
    }
}
'@
    }
    return [AocCred]::Read($Name)
}

$dd = 'day{0:D2}' -f $Day
$dir = Join-Path $PSScriptRoot "..\locus\$dd"
$out = Join-Path $dir "$($dd)_input.txt"
if (Test-Path $out) {
    Write-Host "$out already exists"
    exit 0
}

$cookie = Get-StoredSecret $target
if (-not $cookie) { $cookie = $env:AOC_SESSION }
if (-not $cookie) {
    Write-Error ("No AoC session cookie. Save it once with: cmdkey /generic:$target /user:aoc /pass " +
        "(or set `$env:AOC_SESSION).")
    exit 1
}
$cookie = $cookie.Trim()

$agent = if ($env:AOC_USER_AGENT) { $env:AOC_USER_AGENT } else { 'locus-aoc-input-fetcher' }
$session = New-Object Microsoft.PowerShell.Commands.WebRequestSession
$session.Cookies.Add((New-Object System.Net.Cookie('session', $cookie, '/', '.adventofcode.com')))
$cookie = $null
try {
    $resp = Invoke-WebRequest -UseBasicParsing -Uri "https://adventofcode.com/$Year/day/$Day/input" `
        -WebSession $session -UserAgent $agent -MaximumRedirection 0 -ErrorAction Stop
} catch {
    $status = $_.Exception.Response.StatusCode.value__
    $why = switch ($status) {
        400 { 'the session cookie was rejected; it has probably expired, so save a new one' }
        404 { 'the puzzle is not released yet' }
        500 { 'the session cookie was rejected; it has probably expired, so save a new one' }
        default { "the request failed ($($_.Exception.Message))" }
    }
    Write-Error "day $Day input: $why"
    exit 1
}
if ($resp.StatusCode -ne 200 -or "$($resp.Headers['Content-Type'])" -notmatch '^text/plain') {
    Write-Error "day $Day input: unexpected response (status $($resp.StatusCode)); the cookie may have expired"
    exit 1
}
New-Item -ItemType Directory -Force $dir | Out-Null
# Keep the bytes exactly as served (no BOM, no newline translation).
[IO.File]::WriteAllText((Resolve-Path $dir).Path + "\$($dd)_input.txt", $resp.Content, (New-Object Text.UTF8Encoding $false))
$lines = @($resp.Content -split "`n" | Where-Object { $_ -ne '' }).Count
Write-Host "saved $out ($lines lines)"
exit 0
