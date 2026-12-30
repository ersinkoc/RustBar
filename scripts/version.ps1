# Check, or advance, all RustBar package identities together. PowerShell 7.
[CmdletBinding(SupportsShouldProcess)]
param([switch]$Patch,[string]$Tag,[string]$Previous)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$manifest=Get-Content "$root/Cargo.toml" -Raw
if ($manifest -notmatch '(?m)^version = "(\d+\.\d+\.\d+)"\r?$'){throw 'Invalid application version'}
$current=$Matches[1]
$v=[version]$current
if ($Tag -and $Tag -cne "v$current"){throw "Expected v$current, got $Tag"}
if ($Previous) {
    $base=[version]$Previous
    if ($v.Major -ne $base.Major -or $v.Minor -ne $base.Minor -or $v.Build -le $base.Build) {
        throw "Expected a newer patch in the same series as $Previous"
    }
}
if ($Patch -and ($Tag -or $Previous)){throw 'Run checks separately from updates'}
$next=if($Patch){"$($v.Major).$($v.Minor).$($v.Build+1)"}else{$current}
if(([version]$next).Build -gt 65535){throw 'Patch exceeds the MSIX range'}
$changes=@{}
foreach($file in 'Cargo.toml','Cargo.lock','sdk/Cargo.toml','sdk/Cargo.lock','packaging/AppxManifest.xml','ROADMAP.md'){
    $path=Join-Path $root $file
    $data=[IO.File]::ReadAllText($path)
    $pattern=switch ($file) {
        'packaging/AppxManifest.xml' {'(<Identity [^>]*Version=")(\d+\.\d+\.\d+)(\.0")'}
        'ROADMAP.md' {'(The baseline is \*\*)(\d+\.\d+\.\d+)(\*\*)'}
        default {
            $name=if($file.StartsWith('sdk/')){'rustbar-sdk'}else{'rustbar'}
            '(?m)(^name = "'+$name+'"\r?\nversion = ")(\d+\.\d+\.\d+)(")'
        }
    }
    $hits=[regex]::Matches($data,$pattern)
    if($hits.Count -ne 1 -or $hits[0].Groups[2].Value -ne $current){throw "Version mismatch in $file"}
    $changes[$path]=[regex]::Replace($data,$pattern,('${1}'+$next+'${3}'))
}
if($Patch -and $PSCmdlet.ShouldProcess($root,"Advance RustBar from $current to $next")){
    foreach($path in $changes.Keys){[IO.File]::WriteAllText($path,$changes[$path])}
}
$next
