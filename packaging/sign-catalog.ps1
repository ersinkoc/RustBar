# Run in PowerShell 7. Only the SEC1 public key is written to the checkout.
param([Parameter(Mandatory)][ValidateRange(1,2147483647)][int]$Revision,[switch]$Initialize)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$publicPath=Join-Path $root 'examples/publisher.hex'
$keyName='RustBar.PluginPublisher.P256'
if ($Initialize) {
    if ((Test-Path -LiteralPath $publicPath) -or [Security.Cryptography.CngKey]::Exists($keyName)) {throw 'Publisher already initialized'}
    $params=[Security.Cryptography.CngKeyCreationParameters]::new()
    $params.ExportPolicy=[Security.Cryptography.CngExportPolicies]::None
    $params.KeyUsage=[Security.Cryptography.CngKeyUsages]::Signing
    $key=[Security.Cryptography.CngKey]::Create([Security.Cryptography.CngAlgorithm]::ECDsaP256,$keyName,$params)
} else {
    $key=[Security.Cryptography.CngKey]::Open($keyName)
}
try {
    $signer=[Security.Cryptography.ECDsaCng]::new($key)
    $q=$signer.ExportParameters($false).Q
    $public='04'+[Convert]::ToHexString($q.X)+[Convert]::ToHexString($q.Y)
    if ($Initialize) {[IO.File]::WriteAllText($publicPath,$public)}
    if ($public -ne [IO.File]::ReadAllText($publicPath).Trim()) {throw 'Unexpected signing key'}
    $catalog=Join-Path $root 'examples/catalog.json'
    if (Test-Path -LiteralPath $catalog) {
        $previous=((Get-Content -LiteralPath $catalog -Raw|ConvertFrom-Json).payload|ConvertFrom-Json)
        if ($Revision -le $previous.revision) {throw 'Increase the catalog revision'}
    }
    $entries=[ordered]@{}
    foreach ($file in (Get-ChildItem -LiteralPath (Join-Path $root 'examples/plugins') -File | Sort-Object Name)) {
        if ($file.Name -cnotmatch '^[a-zA-Z0-9_-]{1,80}\.(json|wasm)$') {throw 'Unexpected file in plugin directory'}
        $bytes=[IO.File]::ReadAllBytes($file.FullName)
        if ($file.Extension -eq '.json') {
            # Git stores UTF-8 manifests with LF line endings.
            $bytes=[Text.Encoding]::UTF8.GetBytes([Text.Encoding]::UTF8.GetString($bytes).Replace("`r`n","`n"))
        }
        $entries[$file.Name]=[Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
    }
    $payload=[ordered]@{publisher='ersinkoc/RustBar';revision=$Revision;files=$entries}|ConvertTo-Json -Compress
    $data=[Text.Encoding]::UTF8.GetBytes($payload)
    $signature=$signer.SignData($data,[Security.Cryptography.HashAlgorithmName]::SHA256)
    if (!$signer.VerifyData($data,$signature,[Security.Cryptography.HashAlgorithmName]::SHA256)) {throw 'Signature check failed'}
    [IO.File]::WriteAllText($catalog,([ordered]@{payload=$payload;signature=[Convert]::ToHexString($signature)}|ConvertTo-Json -Compress))
    Write-Output "Signed $($entries.Count) entries at catalog revision $Revision"
} finally {
    if ($signer) {$signer.Dispose()}
    $key.Dispose()
}
