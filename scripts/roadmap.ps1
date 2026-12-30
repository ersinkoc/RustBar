# Summarize the Markdown checklist. Read-only unless -Update is supplied.
[CmdletBinding()]
param(
    [switch]$Update,
    [switch]$Check,
    [string]$Path = (Join-Path (Split-Path $PSScriptRoot -Parent) 'ROADMAP.md')
)
$ErrorActionPreference = 'Stop'
if ($Update -and $Check) { throw 'Choose either -Update or -Check.' }
$file = (Resolve-Path -LiteralPath $Path).Path
$content = [IO.File]::ReadAllText($file)
if ($Update) {
    # Checking an item is enough to retire its old queue label.
    $content = [regex]::Replace($content, '(?m)^(- \[[xX]\] \*\*[A-Z]+-[0-9]{2,}\*\* )@(Next|Verify|Blocked|Later|Research) ', '$1')
}
$nl = if ($content.Contains("`r`n")) { "`r`n" } else { "`n" }
$start = '<!-- progress:start -->'
$end = '<!-- progress:end -->'
$first = $content.IndexOf($start)
$last = $content.IndexOf($end)
if ($first -lt 0 -or $last -le $first -or $first -ne $content.LastIndexOf($start) -or $last -ne $content.LastIndexOf($end)) {
    throw 'Expected one ordered pair of progress markers.'
}
$areas = [ordered]@{}
$ids = @{}
$kinds = @('Done','Next','Verify','Blocked','Later','Research')
$counts = [ordered]@{}
foreach ($kind in $kinds) { $counts[$kind] = 0 }
$section = $null
$lineNumber = 0
foreach ($line in ($content -split '\r?\n')) {
    $lineNumber++
    if ($line -match '^## ') { $section = $null }
    if ($line -match '^### ([A-Za-z0-9 ]+)$') {
        $section = $Matches[1]
        if ($areas.Contains($section)) { throw "Duplicate heading at line $lineNumber" }
        $areas[$section] = [ordered]@{}
        foreach ($kind in $kinds) { $areas[$section][$kind] = 0 }
    }
    if ($line -notmatch '^\s*[-*] \[.\]') { continue }
    if (!$section -or $line -cnotmatch '^- \[([ xX])\] \*\*([A-Z]+-[0-9]{2,})\*\* (.+)$') {
        throw "Invalid task or missing area heading at line $lineNumber"
    }
    $id = $Matches[2]
    $description = $Matches[3]
    $done = $Matches[1] -eq 'x'
    if ($ids.ContainsKey($id)) { throw "Duplicate ID $id at line $lineNumber" }
    $ids[$id] = $true
    if ($done) {
        $kind = 'Done'
        if ($description -cmatch '^@(Next|Verify|Blocked|Later|Research) ') { throw "Remove the open status from completed task $id" }
    } elseif ($description -cmatch '^@(Next|Verify|Blocked|Later|Research) .+') {
        $kind = $Matches[1]
    } else { throw "Missing or unknown status for $id" }
    $areas[$section][$kind]++
    $counts[$kind]++
}
if (!$ids.Count) { throw 'No tasks found.' }
$open = $ids.Count - $counts.Done
$summary = @(
    "**$($counts.Done) completed · $open open · $($ids.Count) tracked**",
    '',
    '| Area | Done | Next | Verify | Blocked | Later | Research | Open |',
    '| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |'
)
foreach ($section in @($areas.Keys) + @('Total')) {
    $row = if ($section -eq 'Total') { $counts } else { $areas[$section] }
    $label = if ($section -eq 'Total') { '**Total**' } else { "[$section](#$($section.ToLowerInvariant().Replace(' ','-')))" }
    $total = ($row.Values | Measure-Object -Sum).Sum
    if (!$total) { throw "No tasks under $section" }
    $summary += "| $label | $($row.Values -join ' | ') | $($total - $row.Done) |"
}
$block = $summary -join $nl
$rendered = $content.Substring(0,$first + $start.Length) + $nl + $block + $nl + $content.Substring($last)
if ($rendered -cne $content) {
    if ($Check) { throw 'Stale roadmap totals. Run scripts/roadmap.ps1 -Update.' }
    if ($Update) { [IO.File]::WriteAllText($file,$rendered,[Text.UTF8Encoding]::new($false)) }
}
$block
