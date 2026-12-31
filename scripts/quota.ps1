# Feed a Claude status line or an explicit Gemini quota snapshot to RustBar.
# No profile edits, credential lookup, model requests or transcript scanning.
[CmdletBinding(DefaultParameterSetName='Claude')]
param(
    [Parameter(Mandatory,ParameterSetName='Claude')][switch]$Claude,
    [Parameter(Mandatory,ParameterSetName='Gemini')][ValidatePattern('^[a-zA-Z0-9._ -]{1,48}$')][string]$Model,
    [Parameter(Mandatory,ParameterSetName='Gemini')][ValidateRange(0,100)][double]$RemainingPercent,
    [Parameter(Mandatory,ParameterSetName='Gemini')][DateTimeOffset]$ResetsAt,
    [string]$Binary = "$env:LOCALAPPDATA\Programs\RustBar\rustbar.exe"
)
$ErrorActionPreference='Stop'
if ($Claude) {
    $record = [Console]::ReadLine() | ConvertFrom-Json
    if (!$record.rate_limits) { return }
    $data = @{rate_limits=$record.rate_limits}
    $mode = '--quota-claude'
} else {
    if ($ResetsAt -le [DateTimeOffset]::UtcNow) {throw 'Expected a future reset time'}
    $data = @{buckets=@(@{modelId=$Model;remainingFraction=($RemainingPercent/100.0);resetTime=$ResetsAt.ToUnixTimeSeconds()})}
    $mode = '--quota-gemini'
}
$info = [Diagnostics.ProcessStartInfo]::new((Resolve-Path -LiteralPath $Binary).Path, $mode)
$info.UseShellExecute=$false
$info.CreateNoWindow=$true
$info.RedirectStandardInput=$true
$info.StandardInputEncoding=[Text.UTF8Encoding]::new($false)
$child=[Diagnostics.Process]::Start($info)
try {
    $child.StandardInput.WriteLine(($data|ConvertTo-Json -Compress -Depth 6))
    $child.StandardInput.Close()
    if (!$child.WaitForExit(5000)) { $child.Kill(); throw 'Quota import timed out' }
    if ($child.ExitCode) {throw 'Quota data unavailable or invalid'}
} finally { $child.Dispose() }
if ($Claude) {
    foreach ($key in 'five_hour','seven_day') {
        $limit=$record.rate_limits.$key
        if ($null -ne $limit.used_percentage) {
            "$key $($limit.used_percentage)% used"
        }
    }
}
