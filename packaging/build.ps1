$ErrorActionPreference="Stop"
$root=Split-Path $PSScriptRoot -Parent
$version=& "$root/scripts/version.ps1"
$stage=Join-Path $root "target\msix"
$assets=Join-Path $stage Assets
New-Item -ItemType Directory -Force $assets | Out-Null
Copy-Item -LiteralPath "$root\target\release\rustbar.exe","$PSScriptRoot\AppxManifest.xml" -Destination $stage
Add-Type -AssemblyName System.Drawing
foreach($item in @(@("StoreLogo",50),@("Icon",44),@("Tile",150))){
    $size=$item[1]
    $bitmap=[Drawing.Bitmap]::new($size,$size)
    $g=[Drawing.Graphics]::FromImage($bitmap)
    $g.Clear([Drawing.Color]::FromArgb(16,18,30))
    $g.SmoothingMode="AntiAlias"
    foreach($i in 0..3){
        $height=@(.33,.64,.48,.23)[$i]*$size
        $x=(.245+.17*$i)*$size
        $pen=[Drawing.Pen]::new($(if($i -eq 3){[Drawing.Color]::Aquamarine}else{[Drawing.Color]::FromArgb(189,172,255)}),$size*.106)
        $pen.StartCap="Round"
        $pen.EndCap="Round"
        $g.DrawLine($pen,[single]$x,[single](($size-$height)/2),[single]$x,[single](($size+$height)/2))
        $pen.Dispose()
    }
    $bitmap.Save("$assets\$($item[0]).png",[Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose()
    $bitmap.Dispose()
}
$packer=Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe"|Sort-Object FullName -Descending|Select-Object -First 1
& $packer.FullName pack /o /d $stage /p "$root\target\RustBar-$version-unsigned.msix"
if($LASTEXITCODE){throw "MSIX validation failed"}
