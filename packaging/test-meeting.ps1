param([switch]$Fixture)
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
    $timer=[Windows.Forms.Timer]::new()
    $timer.Interval=60000
    $timer.Add_Tick({$form.Close()})
    $timer.Start()
    [void]$form.ShowDialog()
    if ($form.Tag -ne 7){exit 1}
    exit 0
}
$test=cargo test --locked --release --no-run --message-format=json | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.executable -and $_.target.name -eq 'rustbar' } | Select-Object -Last 1
if (!$test.executable) {throw 'Test binary unavailable'}
$form=Start-Process (Get-Process -Id $PID).Path -WindowStyle Hidden -ArgumentList "-NoProfile -STA -File ""$PSCommandPath"" -Fixture" -PassThru
try {
    for ($i=0;$i -lt 100;$i++){
        Start-Sleep -Milliseconds 100
        $form.Refresh()
        if ($form.MainWindowTitle -eq "RustBar.MeetingFixture-$($form.Id)"){break}
        if ($form.HasExited){throw "Local test window unavailable"}
    }
    $env:RUSTBAR_MEETING_PID=$form.Id
    $p=Start-Process $test.executable -WindowStyle Hidden -ArgumentList 'meeting::tests::native_controls','--ignored','--exact','--nocapture' -PassThru -RedirectStandardOutput 'meeting-probe.log' -RedirectStandardError 'meeting-actions.log'
    if (!$p.WaitForExit(48000)){throw 'Meeting probe timed out'}
    Get-Content meeting-actions.log,meeting-probe.log
    if ($p.ExitCode -ne 0 -or !$form.WaitForExit(5000) -or $form.ExitCode -ne 0){throw 'Local toolbar did not confirm every action'}
} finally {
    Remove-Item Env:\RUSTBAR_MEETING_PID -ErrorAction SilentlyContinue
    if (!$form.HasExited){[void]$form.CloseMainWindow()}
}
