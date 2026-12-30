param([switch]$Fixture,[switch]$Pair)
$ErrorActionPreference='Stop'
if ($Fixture) {
    Add-Type -AssemblyName System.Windows.Forms
    $form=[Windows.Forms.Form]::new()
    $form.Text="RustBar.MeetingFixture-$PID"
    $form.Size=[Drawing.Size]::new(555,125)
    $form.Tag=0
    $form.Add_Shown({$form.Show();$form.WindowState='Normal'})
    foreach ($name in 'Mute','Start video','Share screen','Leave call') {
        $button=[Windows.Forms.Button]::new()
        $button.Text=$name
        $button.Width=120
        $button.Height=40
        $button.Location=[Drawing.Point]::new((10+$form.Controls.Count*130),18)
        $button.Add_Click({
            $expected=@('Mute','Unmute','Start video','Stop video','Share screen','Stop sharing','Leave call')[$form.Tag]
            if ($this.Text -ne $expected) {$form.Tag=-1;$form.Close();return}
            $form.Tag++
            if ($form.Tag -eq 7) {$form.Close();return}
            $this.Text=@('Unmute','Mute','Stop video','Start video','Stop sharing','Share screen')[$form.Tag-1]
        })
        $form.Controls.Add($button)
    }
    if ($Pair) {
        $other=[Windows.Forms.Form]::new()
        $other.Text="$($form.Text)-second"
        $other.Size=$form.Size
        $form.StartPosition='Manual'
        $other.StartPosition='Manual'
        $form.Location=[Drawing.Point]::new(60,90)
        $other.Location=[Drawing.Point]::new(60,250)
        foreach($source in $form.Controls){
            $control=[Windows.Forms.Button]::new()
            $control.Text=$source.Text
            $control.Bounds=$source.Bounds
            $control.Add_Click({$form.Tag=-1;$form.Close()})
            $other.Controls.Add($control)
        }
        $form.Add_Shown({$other.Show()})
    }
    $timer=[Windows.Forms.Timer]::new()
    $timer.Interval=60000
    if ($Pair) {
        # A modal form cannot be closed by Process.CloseMainWindow while its
        # owner is disabled. Keep the survivor available for the final read.
        $other.Add_FormClosed({$timer.Stop();$timer.Interval=1700;$timer.Start()})
    }
    $timer.Add_Tick({$form.Close()})
    $timer.Start()
    [void]$form.ShowDialog()
    if ($Pair -and $form.Tag -eq 0 -and !$other.Visible){exit 0}
    if ($form.Tag -ne 7){exit 1}
    exit 0
}
$test=cargo test --locked --release --no-run --message-format=json | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.executable -and $_.target.name -eq 'rustbar' } | Select-Object -Last 1
if (!$test.executable) {throw 'Test binary unavailable'}
$option=if($Pair){' -Pair'}else{''}
$case=if($Pair){'meeting::tests::concurrent_controls'}else{'meeting::tests::native_controls'}
$form=Start-Process (Get-Process -Id $PID).Path -WindowStyle Hidden -ArgumentList "-NoProfile -STA -File ""$PSCommandPath"" -Fixture$option" -PassThru
try {
    for ($i=0;$i -lt 100;$i++){
        Start-Sleep -Milliseconds 100
        $form.Refresh()
        if ($form.MainWindowTitle -like "RustBar.MeetingFixture-$($form.Id)*"){break}
        if ($form.HasExited){throw "Local test window unavailable"}
    }
    if($Pair){Start-Sleep -Milliseconds 600}
    $env:RUSTBAR_MEETING_PID=$form.Id
    $p=Start-Process $test.executable -WindowStyle Hidden -ArgumentList $case,'--ignored','--exact','--nocapture' -PassThru -RedirectStandardOutput 'meeting-probe.log' -RedirectStandardError 'meeting-actions.log'
    if (!$p.WaitForExit(48000)){throw 'Meeting probe timed out'}
    Get-Content meeting-actions.log,meeting-probe.log
    if ($p.ExitCode -ne 0 -or !$form.WaitForExit(5000) -or $form.ExitCode -ne 0){throw "Toolbar verification failed. Probe $($p.ExitCode), fixture $($form.ExitCode)"}
} finally {
    Remove-Item Env:\RUSTBAR_MEETING_PID -ErrorAction SilentlyContinue
    if (!$form.HasExited){[void]$form.CloseMainWindow()}
}
