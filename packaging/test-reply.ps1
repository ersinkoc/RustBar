param([switch]$Fixture)
$ErrorActionPreference='Stop'
if ($Fixture) {
    Add-Type -AssemblyName System.Windows.Forms
    $form=[Windows.Forms.Form]::new()
    $form.Text="RustBar.LocalReplyFixture-$PID"
    $form.Add_Shown({$form.Show();$form.WindowState="Normal"})
    $form.Size=[Drawing.Size]::new(360,180)
    $label=[Windows.Forms.Label]::new()
    $label.Text='Local test message'
    $label.AutoSize=$true
    $label.Location=[Drawing.Point]::new(10,12)
    $box=[Windows.Forms.TextBox]::new()
    $box.Location=[Drawing.Point]::new(10,48)
    $box.Width=290
    $button=[Windows.Forms.Button]::new()
    $button.Text='Send'
    $button.Location=[Drawing.Point]::new(10,90)
    $button.Add_Click({
        $form.Tag=$box.Text
        $form.Close()
    })
    $form.Controls.AddRange(@($label,$box,$button))
    $timer=[Windows.Forms.Timer]::new()
    $timer.Interval=90000
    $timer.Add_Tick({$form.Close()})
    $timer.Start()
    [void]$form.ShowDialog()
    if ($form.Tag -ne 'Hello from RustBar') {exit 1}
    exit 0
}
$hostProcess=(Get-Process -Id $PID).Path
$fixtureProcess=Start-Process -FilePath $hostProcess -WindowStyle Hidden -ArgumentList "-NoProfile -STA -File ""$PSCommandPath"" -Fixture" -PassThru
try {
    for ($i=0;$i -lt 100;$i++){
        Start-Sleep -Milliseconds 100
        $fixtureProcess.Refresh()
        if ($fixtureProcess.MainWindowTitle -eq "RustBar.LocalReplyFixture-$($fixtureProcess.Id)"){break}
        if ($fixtureProcess.HasExited){throw "Local test window unavailable"}
    }
    $env:RUSTBAR_FIXTURE_PID=$fixtureProcess.Id
    cargo test --release --locked surfaces::tests::local_reply -- --ignored --nocapture
    if ($LASTEXITCODE -ne 0 -or !$fixtureProcess.WaitForExit(5000) -or $fixtureProcess.ExitCode -ne 0){throw "Local reply did not complete"}
    Write-Output 'Local reply verified. No external message was sent.'
} finally {
    Remove-Item Env:\RUSTBAR_FIXTURE_PID -ErrorAction SilentlyContinue
    if (!$fixtureProcess.HasExited){[void]$fixtureProcess.CloseMainWindow();if (!$fixtureProcess.WaitForExit(1500)){$fixtureProcess.Kill()}}
}

