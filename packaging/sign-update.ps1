#Requires -Version 7.4
# A dedicated release key. Never reuse the plugin publisher key.
[CmdletBinding(DefaultParameterSetName='Sign')]
param(
    [Parameter(Mandatory,ParameterSetName='Setup')][switch]$Initialize,
    [Parameter(Mandatory,ParameterSetName='Sign')][string]$Binary,
    [Parameter(Mandatory,ParameterSetName='Sign')][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [Parameter(Mandatory,ParameterSetName='Sign')][string]$OutputPath
)
$ErrorActionPreference='Stop'
$public=Join-Path $PSScriptRoot 'update-public.hex'
$signer=[Security.Cryptography.ECDsa]::Create([Security.Cryptography.ECCurve+NamedCurves]::nistP256)
try {
    if($IsWindows){$path=Join-Path $env:LOCALAPPDATA 'RustBarSigning\updates.dpapi'}
    if($Initialize) {
        if(!$IsWindows -or (Test-Path $public) -or (Test-Path $path)){throw 'Initialize once on Windows in a checkout without a key.'}
        [void][IO.Directory]::CreateDirectory((Split-Path $path -Parent))
        $bytes=$signer.ExportPkcs8PrivateKey()
        $protected=[Security.Cryptography.ProtectedData]::Protect($bytes,$null,'CurrentUser')
        [IO.File]::WriteAllBytes($path,$protected)
    } else {
        if($env:RUSTBAR_UPDATE_KEY){
            $bytes=[Convert]::FromBase64String($env:RUSTBAR_UPDATE_KEY)
        } elseif($IsWindows -and (Test-Path $path)) {
            $bytes=[Security.Cryptography.ProtectedData]::Unprotect([IO.File]::ReadAllBytes($path),$null,'CurrentUser')
        } else {throw 'No application signing key configured.'}
        $consumed=0
        $signer.ImportPkcs8PrivateKey($bytes,[ref]$consumed)
        if($consumed -ne $bytes.Length){throw 'Invalid key length'}
    }
    $q=$signer.ExportParameters($false).Q
    $encoded='04'+[Convert]::ToHexString($q.X)+[Convert]::ToHexString($q.Y)
    if($Initialize){
        [IO.File]::WriteAllText($public,$encoded+[Environment]::NewLine)
        Write-Output 'Created application verification key.'
        return
    }
    if($encoded -cne [IO.File]::ReadAllText($public).Trim()){throw 'Unexpected release signing key.'}
    $file=Get-Item -LiteralPath $Binary
    $hash=(Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    $payload=[ordered]@{product='ersinkoc/RustBar';platform='windows-x64';version=$Version;size=$file.Length;sha256=$hash} | ConvertTo-Json -Compress
    $data=[Text.Encoding]::UTF8.GetBytes($payload)
    $signature=$signer.SignData($data,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.DSASignatureFormat]::IeeeP1363FixedFieldConcatenation)
    if(!$signer.VerifyData($data,$signature,[Security.Cryptography.HashAlgorithmName]::SHA256)){throw 'Signature verification failed'}
    [IO.File]::WriteAllText($OutputPath,([ordered]@{payload=$payload;signature=[Convert]::ToHexString($signature)}|ConvertTo-Json -Compress))
    Write-Output "Signed RustBar $Version ($hash)"
} finally {
    if($bytes){[Array]::Clear($bytes,0,$bytes.Length)}
    $signer.Dispose()
}
