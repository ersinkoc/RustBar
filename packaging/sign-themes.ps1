# Run in PowerShell 7. Only the SEC1 public key is written to the checkout.
param([Parameter(Mandatory)][ValidateRange(1,2147483647)][int]$Revision)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$publicPath=Join-Path $root 'examples/publisher.hex'
$keyName='RustBar.PluginPublisher.P256'
$key=[Security.Cryptography.CngKey]::Open($keyName)
try {
    $signer=[Security.Cryptography.ECDsaCng]::new($key)
    $q=$signer.ExportParameters($false).Q
    $public='04'+[Convert]::ToHexString($q.X)+[Convert]::ToHexString($q.Y)

    if ($public -ne [IO.File]::ReadAllText($publicPath).Trim()) {throw 'Unexpected signing key'}
    $catalog=Join-Path $root 'examples/themes.json'
    if (Test-Path -LiteralPath $catalog) {
        $previous=((Get-Content -LiteralPath $catalog -Raw|ConvertFrom-Json).payload|ConvertFrom-Json)
        if ($Revision -le $previous.revision) {throw 'Increase the theme catalog revision'}
    }
    $entries=Get-Content -LiteralPath (Join-Path $PSScriptRoot 'themes.json') -Raw | ConvertFrom-Json
    $payload=[ordered]@{publisher='ersinkoc/RustBar';kind='themes';revision=$Revision;themes=$entries}|ConvertTo-Json -Depth 6 -Compress
    $data=[Text.Encoding]::UTF8.GetBytes($payload)
    $signature=$signer.SignData($data,[Security.Cryptography.HashAlgorithmName]::SHA256)
    if (!$signer.VerifyData($data,$signature,[Security.Cryptography.HashAlgorithmName]::SHA256)) {throw 'Signature check failed'}
    [IO.File]::WriteAllText($catalog,([ordered]@{payload=$payload;signature=[Convert]::ToHexString($signature)}|ConvertTo-Json -Compress))
    Write-Output "Signed $($entries.Count) entries at catalog revision $Revision"
} finally {
    if ($signer) {$signer.Dispose()}
    $key.Dispose()
}
