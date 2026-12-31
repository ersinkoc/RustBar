# Verify the rendered split dock separately from the native region fixture.
param([string]$Directory=(Join-Path $PSScriptRoot '../docs/screenshots'))
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
foreach($i in 0..4){
    $frame=[Drawing.Bitmap]::new((Resolve-Path "$Directory/form-$i.png").Path)
    try{
        $scale=$frame.Height/68.0
        if([math]::Abs($frame.Width-1080*$scale) -gt 6){throw 'Expected a full-width floating dock'}
        function Assert-DockPixel([double]$X,[double]$Y,[bool]$Visible){
            $alpha=$frame.GetPixel([int]($X*$scale),[int]($Y*$scale)).A
            if(($Visible -and $alpha -eq 0) -or (!$Visible -and $alpha -ne 0)){
                throw "Unexpected opacity for shape $i at ($X,$Y) alpha=$alpha"
            }
        }
        foreach($x in 25,210,282,540,750,810,1040){Assert-DockPixel $x 34 $true}
        Assert-DockPixel 252 34 ($i -in 2,3)
        Assert-DockPixel 776 34 ($i -eq 2)
        Assert-DockPixel 540 2 ($i -eq 4)
        Assert-DockPixel 110 7 ($i -in 1,2,3)
        Assert-DockPixel 2 6 $false
        "Shape $i verified at $($frame.Width) x $($frame.Height)"
    } finally {$frame.Dispose()}
}
