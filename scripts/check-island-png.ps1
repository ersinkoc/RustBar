# Verify the English, bottom-edge, wide Island captures against the expected silhouette.
param([string]$Directory=(Join-Path $PSScriptRoot '../docs/screenshots'))
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$scenes=@('island','island-focus','island-power','island-files','frame-meter')
if (!$PSBoundParameters.ContainsKey('Directory') -or (Test-Path "$Directory/island-quotas.png")) { $scenes+='island-quotas' }
foreach($name in $scenes){
    $image=[Drawing.Bitmap]::new((Resolve-Path "$Directory/$name.png").Path)
    try{
        $scale=$image.Height/492.0
        $width=[math]::Round($image.Width/$scale)
        if($width -lt 850){throw 'Expected split dock'}
        $middle=[math]::Floor($width/2)
        foreach($sample in @(@(0,0),@(50,180),@($middle,420),@(252,458),@(($width-304),458))){
            $pixel=$image.GetPixel([int]($sample[0]*$scale),[int]($sample[1]*$scale))
            if($pixel.ToArgb() -ne 0){throw "$name has a colored backdrop at $sample"}
        }
        foreach($sample in @(@($middle,100),@(50,458),@($middle,458),@(($width-50),458))){
            if(!$image.GetPixel([int]($sample[0]*$scale),[int]($sample[1]*$scale)).A){throw "$name lost content at $sample"}
        }
        "Verified $name.png outside the panel, between surfaces and inside all three dock sections"
    }finally{$image.Dispose()}
}
