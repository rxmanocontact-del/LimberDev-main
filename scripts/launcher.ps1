# A small launcher for the low-memory build: pick the game and a save profile, Play, or Warm Up All Shaders.
#   Launcher.cmd   (beside victory.exe in a release folder, or the repository's root)
#
# The look (dark panel, green accent) follows VIctoryLauncher 1.2.1 by asdaasdsaddf (klklk#9353 on
# Fluxer), GPL-3.0; nothing else of it is used here: no settings pages, no updates, no network.
#
# - Game: the path of game_scarlett_master.exe is kept in launcher-settings.txt beside Launcher.cmd (with the
#   profile and the options below); asked for at the first start, Change... picks another.
# - Save profile: Current (your own saves, as always) or a save in the saves\ folder beside Launcher.cmd,
#   played from a copy of its own (scripts\save-profiles.ps1: your own saves are never swapped or touched).
# - Play: victory.exe play <game> --res 1440 --dlss quality --low-memory (Series X profile; the Series S
#   profile is not offered by this build), plus the options ticked. NVIDIA's DLSS files from nvidia-sdk\ if there.
# - Warm Up All Shaders: scripts\warm-all.ps1 in the background: victory.exe preload (every shader translated,
#   every pipeline built into the shader cache the game starts with), then, ticked, each save played for a
#   while (scripts\warm-saves.ps1). Its output goes to launcher-logs\, which this window reads as it grows
#   (a timer, so the window never waits on it): a progress bar, the stage and an elapsed time; the raw log
#   under "Show log". Stopped, it goes on where it was the next time.
# - -Snapshot <png>: draws the window into a picture and exits (for checking the layout).
param([string]$Snapshot = '')
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
[System.Windows.Forms.Application]::EnableVisualStyles()
# Text through GDI (ClearType) rather than GDI+, which drew it soft; before any window is made.
try { [System.Windows.Forms.Application]::SetCompatibleTextRenderingDefault($false) } catch {}

$root = Split-Path $PSScriptRoot -Parent
. (Join-Path $PSScriptRoot 'warm-progress.ps1')
. (Join-Path $PSScriptRoot 'save-profiles.ps1')
$victory = @((Join-Path $root 'victory.exe'), (Join-Path $root 'target\fast\victory.exe')) | Where-Object { Test-Path $_ } | Select-Object -First 1
$settingsFile = Join-Path $root 'launcher-settings.txt'
$logDir = Join-Path $root 'launcher-logs'
$savesDir = Join-Path $root 'saves'
$nativeKeys = Join-Path $root 'kbm\data\native-keys.txt'
$dot = [string][char]0x00B7; $times = [string][char]0x00D7; $dash = [string][char]0x2014

# launcher-settings.txt: key=value lines.
function Read-Settings {
    $s = @{}
    if (Test-Path $settingsFile) {
        foreach ($line in Get-Content $settingsFile) { $i = $line.IndexOf('='); if ($i -gt 0) { $s[$line.Substring(0, $i)] = $line.Substring($i + 1) } }
    }
    $s
}
$settings = Read-Settings
function Save-Settings { $settings.GetEnumerator() | Sort-Object Name | ForEach-Object { "$($_.Name)=$($_.Value)" } | Out-File $settingsFile -Encoding utf8 }

# Colours and type: graphite with one warm accent (a sunset coral, the gradient strip under the title
# runs from it to amber); status colours are shown as chips (their colour on a dark tint of it).
function Html([string]$h) { [Drawing.ColorTranslator]::FromHtml($h) }
$bg = Html '#0E0F12'; $panel = Html '#16181D'; $line2 = Html '#262931'; $field = Html '#0E0F12'; $hover = Html '#1F2228'
$text = Html '#F2F3F5'; $dim = Html '#A3A9B3'
$accent = Html '#F2557A'; $accentHot = Html '#FF6E8F'; $accent2 = Html '#FF9F43'
$amber = Html '#FFB547'; $red = Html '#FF6B6B'; $blue = Html '#6CB4FF'; $green = Html '#5BD69A'
function Font([double]$size, [string]$style = 'Regular', [string]$family = 'Segoe UI') { New-Object Drawing.Font($family, $size, [Drawing.FontStyle]$style) }
# $c laid over the background at a share $a (for chips and hovers).
function Tint($c, [double]$a) { [Drawing.Color]::FromArgb([int]($bg.R + ($c.R - $bg.R) * $a), [int]($bg.G + ($c.G - $bg.G) * $a), [int]($bg.B + ($c.B - $bg.B) * $a)) }

$W = 720
$form = New-Object Windows.Forms.Form
$form.Text = 'VIctory - low-memory'; $form.BackColor = $bg; $form.ForeColor = $text
$form.FormBorderStyle = 'FixedSingle'; $form.MaximizeBox = $false; $form.StartPosition = 'CenterScreen'
$form.Font = Font 9.75; $form.AutoScaleMode = 'Dpi'
# A dark title bar (Windows 10 2004 and later; elsewhere nothing happens).
try {
    Add-Type -Namespace Launcher -Name Dwm -MemberDefinition '[DllImport("dwmapi.dll")] public static extern int DwmSetWindowAttribute(IntPtr h, int a, ref int v, int s);' -ErrorAction Stop
    $form.Add_HandleCreated({ $on = 1; [void][Launcher.Dwm]::DwmSetWindowAttribute($form.Handle, 20, [ref]$on, 4) })
} catch {}
$icon = Join-Path $root 'app.ico'; if (Test-Path $icon) { $form.Icon = New-Object Drawing.Icon($icon) }

function Add-Label($parent, $t, $x, $y, $w, $h, $color, $font = $null, $align = 'TopLeft') {
    $l = New-Object Windows.Forms.Label; $l.Text = $t; $l.Location = New-Object Drawing.Point($x, $y)
    $l.Size = New-Object Drawing.Size($w, $h); $l.ForeColor = $color; $l.BackColor = $parent.BackColor; $l.UseCompatibleTextRendering = $false
    $l.TextAlign = $align; $l.AutoEllipsis = $true; if ($font) { $l.Font = $font }
    $parent.Controls.Add($l); $l
}
function Add-Button($parent, $t, $x, $y, $w, $h, $back, $fore, $font = $null) {
    $b = New-Object Windows.Forms.Button; $b.Text = $t; $b.Location = New-Object Drawing.Point($x, $y)
    $b.Size = New-Object Drawing.Size($w, $h); $b.FlatStyle = 'Flat'; $b.BackColor = $back; $b.ForeColor = $fore
    $b.FlatAppearance.BorderColor = $(if ($back -eq $panel) { $line2 } else { $back }); $b.FlatAppearance.BorderSize = 1
    # Hover and press: the accent a shade lighter, the quiet buttons a shade of grey.
    $b.FlatAppearance.MouseOverBackColor = $(if ($back -eq $accent) { $accentHot } else { $hover })
    $b.FlatAppearance.MouseDownBackColor = $(if ($back -eq $accent) { $accent } else { $line2 })
    $b.Cursor = 'Hand'; $b.Font = $(if ($font) { $font } else { Font 9.75 'Bold' })
    $parent.Controls.Add($b); $b
}
# A card: a panel with a hairline border and a small caption.
function Add-Card($caption, $y, $h) {
    $p = New-Object Windows.Forms.Panel; $p.Location = New-Object Drawing.Point(20, $y); $p.Size = New-Object Drawing.Size(($W - 40), $h)
    $p.BackColor = $panel; $form.Controls.Add($p)
    $p.Add_Paint({ param($s, $e) $pen = New-Object Drawing.Pen($line2); $e.Graphics.DrawRectangle($pen, 0, 0, $s.Width - 1, $s.Height - 1); $pen.Dispose() })
    Add-Label $p $caption.ToUpper() 16 9 400 18 $dim (Font 8 'Bold') | Out-Null
    $p
}
function Add-Check($parent, $t, $x, $y, $w, $key) {
    $c = New-Object Windows.Forms.CheckBox; $c.Text = $t; $c.Location = New-Object Drawing.Point($x, $y); $c.Size = New-Object Drawing.Size($w, 24)
    $c.ForeColor = $text; $c.BackColor = $parent.BackColor; $c.UseCompatibleTextRendering = $false; $c.Cursor = 'Hand'
    # The box drawn over the system's (white on dark): an outline, filled with the accent and a tick when on.
    $c.Add_Paint({ param($s, $e)
        $g = $e.Graphics; $g.SmoothingMode = 'AntiAlias'
        $box = New-Object Drawing.Rectangle(0, [int](($s.Height - 15) / 2), 14, 14)
        $under = New-Object Drawing.SolidBrush($s.Parent.BackColor); $g.FillRectangle($under, $box.X, $box.Y, 15, 15); $under.Dispose()
        if ($s.Checked) {
            $fillB = New-Object Drawing.SolidBrush($accent); $g.FillRectangle($fillB, $box); $fillB.Dispose()
            $pen = New-Object Drawing.Pen([Drawing.Color]::White, 2)
            $g.DrawLines($pen, [Drawing.Point[]]@((New-Object Drawing.Point(($box.X + 3), ($box.Y + 7))), (New-Object Drawing.Point(($box.X + 6), ($box.Y + 10))), (New-Object Drawing.Point(($box.X + 11), ($box.Y + 4)))))
            $pen.Dispose()
        } else {
            $pen = New-Object Drawing.Pen($(if ($s.Enabled) { $dim } else { $line2 })); $g.DrawRectangle($pen, $box); $pen.Dispose()
        }
    })
    if ($key) { $c.Checked = $settings[$key] -eq '1'; $c.Tag = $key; $c.Add_CheckedChanged({ $settings[$this.Tag] = $(if ($this.Checked) { '1' } else { '0' }); Save-Settings }) }
    $parent.Controls.Add($c); $c
}

# Header: title, what Play runs, a status chip, and a thin strip in the accent's gradient.
Add-Label $form 'VIctory' 20 12 200 40 $text (Font 20 'Bold' 'Segoe UI Semibold') | Out-Null
Add-Label $form 'stas' 124 25 60 20 $accent (Font 9.5 'Bold') | Out-Null
Add-Label $form "low-memory build  $dot  Series X  $dot  2560$($times)1440  $dot  DLSS Quality" 23 52 520 20 $dim (Font 9) | Out-Null
$strip = New-Object Windows.Forms.Panel; $strip.Location = New-Object Drawing.Point(20, 76); $strip.Size = New-Object Drawing.Size(($W - 40), 2)
$strip.Add_Paint({ param($s, $e)
    $r = New-Object Drawing.Rectangle(0, 0, $s.Width, $s.Height)
    $g = New-Object Drawing.Drawing2D.LinearGradientBrush($r, $accent, $accent2, 0.0); $e.Graphics.FillRectangle($g, $r); $g.Dispose() })
$form.Controls.Add($strip)
$badge = Add-Label $form 'READY' ($W - 140) 26 120 26 $bg (Font 8.5 'Bold') 'MiddleCenter'
function Set-Badge([string]$t, $color) { $badge.Text = $t; $badge.BackColor = Tint $color 0.18; $badge.ForeColor = $color }
Set-Badge 'READY' $green

# Game.
$y = 88
$cardGame = Add-Card 'Game' $y 74
# The path in a borderless box on a field of its own (the system's box border is white on dark).
$gameFrame = New-Object Windows.Forms.Panel; $gameFrame.Location = New-Object Drawing.Point(16, 32); $gameFrame.Size = New-Object Drawing.Size(($W - 40 - 32 - 130), 28)
$gameFrame.BackColor = $field; $cardGame.Controls.Add($gameFrame)
$gameBox = New-Object Windows.Forms.TextBox; $gameBox.Location = New-Object Drawing.Point(8, 6); $gameBox.Size = New-Object Drawing.Size(($gameFrame.Width - 16), 20)
$gameBox.ReadOnly = $true; $gameBox.BackColor = $field; $gameBox.ForeColor = $text; $gameBox.BorderStyle = 'None'
$gameFrame.Controls.Add($gameBox)
$change = Add-Button $cardGame 'Change...' ($W - 40 - 16 - 120) 32 120 28 $panel $text (Font 9.5)

# Save profile.
$y += 86
$cardSave = Add-Card 'Save profile' $y 96
$profileBox = New-Object Windows.Forms.ComboBox; $profileBox.DropDownStyle = 'DropDownList'; $profileBox.FlatStyle = 'Flat'
$profileBox.Location = New-Object Drawing.Point(16, 34); $profileBox.Size = New-Object Drawing.Size(330, 28)
$profileBox.BackColor = $field; $profileBox.ForeColor = $text; $cardSave.Controls.Add($profileBox)
$resetSave = Add-Button $cardSave 'Reset copy' 358 32 120 28 $panel $text (Font 9.5)
$openSaves = Add-Button $cardSave 'Open saves folder' 490 32 174 28 $panel $text (Font 9.5)
$saveHint = Add-Label $cardSave '' 16 66 ($W - 72) 20 $dim (Font 9)

# Options.
$y += 108
$cardOpt = Add-Card 'Options' $y 88
$optFg = Add-Check $cardOpt 'Frame generation 2X from the start' 16 32 300 'fg2x'
$optHead = Add-Check $cardOpt 'Wait for head maps (faces)' 340 32 300 'headmap'
$optKeys = Add-Check $cardOpt 'Native keyboard (kbm\)' 16 58 300 'nativekeys'
if (-not (Test-Path $nativeKeys)) { $optKeys.Enabled = $false; $optKeys.Checked = $false }

# Actions.
$y += 100
$play = Add-Button $form 'Play' 20 $y 330 52 $accent ([Drawing.Color]::White) (Font 12 'Bold')
$warm = Add-Button $form 'Warm Up All Shaders' 362 $y ($W - 382) 52 $panel $text (Font 12 'Bold')

# Warm-up progress.
$y += 64
$cardWarm = Add-Card 'Warm-up' $y 132
$stage = Add-Label $cardWarm 'Not started' 16 30 500 22 $text (Font 10.5 'Bold')
$elapsed = Add-Label $cardWarm '' ($W - 40 - 16 - 150) 30 150 22 $dim (Font 9.5) 'TopRight'
# The bar: a track and its fill, in the launcher's colours (the system's bar is light grey and animates
# towards its value, so it lags behind what it shows).
$bar = New-Object Windows.Forms.Panel; $bar.Location = New-Object Drawing.Point(16, 60); $bar.Size = New-Object Drawing.Size(($W - 40 - 32 - 64), 12)
$bar.BackColor = $field; $cardWarm.Controls.Add($bar)
$fill = New-Object Windows.Forms.Panel; $fill.Location = New-Object Drawing.Point(0, 0); $fill.Size = New-Object Drawing.Size(0, 12)
$fill.BackColor = $accent; $bar.Controls.Add($fill)
$percent = Add-Label $cardWarm '0%' ($W - 40 - 16 - 54) 55 54 22 $text (Font 10 'Bold') 'TopRight'
$detail = Add-Label $cardWarm '' 16 80 ($W - 72) 20 $dim (Font 9)
$optSaves = Add-Check $cardWarm 'Also play each save, walking and looking around (Current and saves\; about 4 min each)' 16 102 ($W - 72) 'warmsaves'
if (-not $settings.ContainsKey('warmsaves')) { $optSaves.Checked = $true }

# RAM plus page file below what loading a save takes (16 GB PCs): said here before Play, as victory.exe
# says it at the start (working_set.rs, COMMIT_NEEDED).
$y += 144
$warning = $null
try {
    $os = Get-CimInstance Win32_OperatingSystem -ErrorAction Stop
    $ramGb = $os.TotalVisibleMemorySize / 1MB; $commitGb = $os.TotalVirtualMemorySize / 1MB
    # (VICTORY_LAUNCHER_TEST_COMMIT_GB: pretend, for -Snapshot.)
    if ($env:VICTORY_LAUNCHER_TEST_COMMIT_GB) { $commitGb = [double]$env:VICTORY_LAUNCHER_TEST_COMMIT_GB; $ramGb = 16 }
    if ($commitGb -lt 28) {
        $pageGb = [math]::Max(8, [math]::Ceiling(32 - $ramGb))
        $warning = Add-Label $form (("This PC may run out of memory while a save loads (RAM {0:N0} GB plus page file: {1:N0} GB; " +
            "a save needs 23-27). Press Fix it: it gives Windows a {2} GB page file (Windows asks for permission), " +
            "then restart the PC.") -f $ramGb, $commitGb, $pageGb) 20 $y ($W - 180) 52 $amber (Font 9)
        $fixPage = Add-Button $form 'Fix it' ($W - 150) ($y + 8) 130 34 $panel $text (Font 9.5 'Bold')
        $fixPage.Tag = $pageGb * 1024
        $fixPage.Add_Click({
            # set-pagefile.ps1 elevated in a window of its own, which stays open to show what it did.
            $script = Join-Path $PSScriptRoot 'set-pagefile.ps1'
            try {
                Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList ("-NoProfile -ExecutionPolicy Bypass -NoExit -File `"$script`" -SizeMB $($this.Tag)") | Out-Null
                $warning.Text = 'Page file set in the window that opened (if Windows allowed it). Restart the PC, then play.'
            } catch { $warning.Text = "Not changed (Windows did not allow it): $($_.Exception.Message)" }
        })
        $y += 62
    }
} catch {}

# The raw log, tucked away.
$showLog = New-Object Windows.Forms.LinkLabel; $showLog.Text = 'Show log'; $showLog.Location = New-Object Drawing.Point(20, $y); $showLog.Size = New-Object Drawing.Size(120, 20)
$showLog.LinkColor = $dim; $showLog.ActiveLinkColor = $text; $showLog.LinkBehavior = 'HoverUnderline'; $form.Controls.Add($showLog)
$sha = if ($victory) { (Get-FileHash -LiteralPath $victory -Algorithm SHA256).Hash } else { '' }
$shaLabel = Add-Label $form $(if ($victory) { "victory.exe SHA-256 $($sha.Substring(0, 16))..." } else { 'victory.exe not found beside this launcher' }) 150 $y ($W - 170) 20 $(if ($victory) { $dim } else { $red }) (Font 8.5) 'TopRight'
$y += 26
$out = New-Object Windows.Forms.TextBox; $out.Multiline = $true; $out.ScrollBars = 'Vertical'; $out.ReadOnly = $true; $out.WordWrap = $false
$out.Location = New-Object Drawing.Point(20, $y); $out.Size = New-Object Drawing.Size(($W - 40), 190); $out.BackColor = $panel; $out.ForeColor = $dim
$out.BorderStyle = 'None'; $out.Font = Font 8.5 'Regular' 'Consolas'; $out.Visible = $false; $form.Controls.Add($out)
$short = $y + 4; $tall = $y + 200
$form.ClientSize = New-Object Drawing.Size($W, $short)
$showLog.Add_LinkClicked({
    $out.Visible = -not $out.Visible
    $showLog.Text = $(if ($out.Visible) { 'Hide log' } else { 'Show log' })
    $form.ClientSize = New-Object Drawing.Size($W, $(if ($out.Visible) { $tall } else { $short }))
})

# Save profiles.
$profiles = @()
function Fill-Profiles {
    $script:profiles = @(Get-SaveProfiles $savesDir)
    $profileBox.Items.Clear()
    [void]$profileBox.Items.Add('Current (your own saves)')
    foreach ($p in $script:profiles) { [void]$profileBox.Items.Add($p.Name) }
    $want = $settings['profile']; $at = 0
    for ($i = 0; $i -lt $script:profiles.Count; $i++) { if ($script:profiles[$i].Name -eq $want) { $at = $i + 1 } }
    $profileBox.SelectedIndex = $at
}
function Get-Profile { if ($profileBox.SelectedIndex -gt 0) { $script:profiles[$profileBox.SelectedIndex - 1] } else { $null } }
function Show-ProfileHint {
    $p = Get-Profile
    if (-not $p) {
        $n = $script:profiles.Count
        $saveHint.Text = $(if ($n) { "Plays your own saves. $n more in saves\ (each played from a copy of its own)." } else { 'Plays your own saves. Put save folders in saves\ beside Launcher.cmd to switch between them.' })
        $resetSave.Enabled = $false
    } else {
        $copy = Get-ProfileData $p.Name
        $saveHint.Text = $(if (Test-Path -LiteralPath $copy) { "Plays its copy (kept between starts): $copy" } else { "First Play copies it (your own saves stay as they are): $copy" })
        $resetSave.Enabled = -not $script:warming
    }
}
$profileBox.Add_SelectedIndexChanged({
    $p = Get-Profile; $settings['profile'] = $(if ($p) { $p.Name } else { '' }); Save-Settings; Show-ProfileHint
})
$openSaves.Add_Click({ New-Item -ItemType Directory -Force $savesDir | Out-Null; Start-Process explorer.exe -ArgumentList "`"$savesDir`""; Fill-Profiles })
$resetSave.Add_Click({
    $p = Get-Profile; if (-not $p) { return }
    try { $old = Reset-SaveProfile $p; $status = if ($old) { "Copied afresh; the old copy is in $old" } else { 'Copied afresh.' }; $saveHint.Text = $status }
    catch { $saveHint.Text = "Could not reset: $($_.Exception.Message)"; $saveHint.ForeColor = $red }
})

function Pick-Game {
    $dialog = New-Object Windows.Forms.OpenFileDialog
    $dialog.Title = 'Where is game_scarlett_master.exe?'; $dialog.Filter = 'game_scarlett_master.exe|game_scarlett_master.exe|Programs (*.exe)|*.exe'
    $current = $gameBox.Text; if ($current -and (Test-Path (Split-Path $current))) { $dialog.InitialDirectory = Split-Path $current }
    if ($dialog.ShowDialog($form) -eq 'OK') { $settings['game'] = $dialog.FileName; Save-Settings; $gameBox.Text = $dialog.FileName; Update-State }
}
function Update-State {
    $ok = $victory -and $gameBox.Text -and (Test-Path -LiteralPath $gameBox.Text)
    $busy = [bool]$script:warming
    $play.Enabled = $ok -and -not $busy; $warm.Enabled = [bool]$ok
    $profileBox.Enabled = -not $busy; $change.Enabled = -not $busy; $optSaves.Enabled = -not $busy
    $play.BackColor = $(if ($play.Enabled) { $accent } else { $line2 }); $play.FlatAppearance.BorderColor = $play.BackColor
    Show-ProfileHint
    if ($busy) { return }
    if (-not $victory) { Set-Badge 'NO EXE' $red }
    elseif (-not $ok) { Set-Badge 'PICK GAME' $amber }
    elseif ($script:game -and -not $script:game.HasExited) { Set-Badge 'PLAYING' $blue }
    elseif ($script:warmState -and $script:warmState.Finished -eq 'stopped') { Set-Badge 'PAUSED' $amber }
    else { Set-Badge 'READY' $green }
}

# The warm-up's log, read as it grows.
$script:warming = $null; $script:game = $null; $script:warmState = $null
$script:log = $null; $script:pos = 0; $script:partial = ''; $script:began = $null; $script:stopping = $false
function Read-NewLines {
    if (-not $script:log -or -not (Test-Path -LiteralPath $script:log)) { return @() }
    $fs = [IO.File]::Open($script:log, 'Open', 'Read', 'ReadWrite')
    try {
        if ($fs.Length -le $script:pos) { return @() }
        [void]$fs.Seek($script:pos, 'Begin'); $buf = New-Object byte[] ([int][math]::Min(4MB, $fs.Length - $script:pos))
        $n = $fs.Read($buf, 0, $buf.Length); $script:pos += $n
    } finally { $fs.Close() }
    $parts = ($script:partial + [Text.Encoding]::UTF8.GetString($buf, 0, $n)) -split "`r?`n"
    $script:partial = $parts[-1]
    if ($parts.Count -gt 1) { return $parts[0..($parts.Count - 2)] }
    @()
}
function Show-Warm {
    $s = $script:warmState
    $stage.Text = $s.Stage; $detail.Text = $s.Detail
    $fill.Width = [int]($bar.Width * [math]::Min(100, [math]::Max(0, $s.Percent)) / 100); $percent.Text = '{0:0}%' -f [math]::Floor($s.Percent)
    $stage.ForeColor = $(switch ($s.Finished) { 'done' { $green } 'stopped' { $amber } 'failed' { $red } default { $text } })
    $fill.BackColor = $(switch ($s.Finished) { 'stopped' { $amber } 'failed' { $red } default { $accent } })
}
$timer = New-Object Windows.Forms.Timer; $timer.Interval = 250
$timer.Add_Tick({
    if ($script:warming) {
        $lines = @(Read-NewLines)
        $changed = $false; $shown = New-Object System.Collections.Generic.List[string]
        foreach ($l in $lines) {
            if (Update-WarmState $script:warmState $l) { $changed = $true }
            if ($l -notmatch '^\s*progress: ') { $shown.Add(($l -replace '\x1b\[[0-9;]*m', '')) }
        }
        if ($shown.Count) {
            $out.AppendText((($shown -join "`r`n") + "`r`n"))
            if ($out.TextLength -gt 400000) { $out.Text = $out.Text.Substring($out.TextLength - 200000) }
        }
        if ($changed) { Show-Warm }
        $e = (Get-Date) - $script:began
        $elapsed.Text = 'Elapsed {0:00}:{1:00}:{2:00}' -f [math]::Floor($e.TotalHours), $e.Minutes, $e.Seconds
        if ($script:warming.HasExited) {
            foreach ($l in @(Read-NewLines) + @($script:partial)) { [void](Update-WarmState $script:warmState $l) }
            if (-not $script:warmState.Finished) { [void](Update-WarmState $script:warmState 'stage: stopped') }
            $script:warming = $null; $script:stopping = $false
            $warm.Text = 'Warm Up All Shaders'; Show-Warm; Update-State
            switch ($script:warmState.Finished) { 'done' { Set-Badge 'WARMED' $green } 'stopped' { Set-Badge 'PAUSED' $amber } default { Set-Badge 'STOPPED' $red } }
        }
    } elseif ($script:game) {
        if ($script:game.HasExited) { $script:game = $null; Update-State }
    } else { $timer.Stop() }
})

$change.Add_Click({ Pick-Game })
$play.Add_Click({
    $game = $gameBox.Text
    $sdk = Join-Path $root 'nvidia-sdk\Streamline\bin\x64'
    if (Test-Path $sdk) { $env:VICTORY_STREAMLINE_DIR = $sdk }
    $p = Get-Profile
    if ($p) {
        try { $env:VICTORY_DATA_DIR = Use-SaveProfile $p }
        catch { $saveHint.Text = "Could not copy the save: $($_.Exception.Message)"; $saveHint.ForeColor = $red; return }
    } else { Remove-Item Env:VICTORY_DATA_DIR -ErrorAction SilentlyContinue }
    $vargs = @('play', "`"$game`"", '--res', '1440', '--dlss', 'quality', '--low-memory')
    if ($optFg.Checked) { $vargs += @('--framegen', '2') }
    if ($optHead.Checked) { $vargs += @('--set', 'VICTORY_HEAD_MAP_WAIT=1') }
    if ($optKeys.Checked -and (Test-Path $nativeKeys)) {
        $vargs += @('--set', 'VICTORY_KEYBOARD_EVENTS=1', '--set', 'VICTORY_NATIVE_INPUT=1', '--set', "`"VICTORY_NATIVE_KEYS=$nativeKeys`"")
    }
    $script:game = Start-Process -FilePath $victory -ArgumentList $vargs -WorkingDirectory $root -PassThru
    Remove-Item Env:VICTORY_DATA_DIR -ErrorAction SilentlyContinue
    Set-Badge 'PLAYING' $blue
    $stage.Text = $(if ($p) { "Started with save profile $($p.Name). Close the game window to stop it." } else { 'Started. Close the game window to stop it.' })
    $stage.ForeColor = $accent; $timer.Start()
})
$warm.Add_Click({
    if ($script:warming) {
        # Stop: the preload at once, a save's game closed as its close box does; it resumes next time.
        New-Item -ItemType Directory -Force (Join-Path (Get-LauncherHome) 'warm') | Out-Null
        Set-Content -LiteralPath (Join-Path (Get-LauncherHome) 'warm\stop') -Value 'stop'
        $script:stopping = $true; $warm.Text = 'Stopping...'; Set-Badge 'STOPPING' $amber
        return
    }
    New-Item -ItemType Directory -Force $logDir | Out-Null
    $script:log = Join-Path $logDir ('warmup-{0:yyyyMMdd-HHmmss}.log' -f (Get-Date)); $script:pos = 0; $script:partial = ''; $out.Clear()
    $saves = @()
    if ($optSaves.Checked) { $saves = @($script:profiles | ForEach-Object { Join-Path $savesDir $_.Name }) }
    $script:warmState = New-WarmState $(if ($optSaves.Checked) { 1 + $saves.Count } else { 0 })
    $sdk = Join-Path $root 'nvidia-sdk\Streamline\bin\x64'
    $wa = "-NoProfile -ExecutionPolicy Bypass -File `"$(Join-Path $PSScriptRoot 'warm-all.ps1')`" -Victory `"$victory`" -Game `"$($gameBox.Text)`""
    if ($optSaves.Checked) { $wa += ' -Current'; if ($saves.Count) { $wa += " -Saves `"$($saves -join '|')`"" } }
    if (Test-Path $sdk) { $wa += " -StreamlineDir `"$sdk`"" }
    $cmd = "powershell.exe $wa > `"$($script:log)`" 2>&1"
    $script:warming = Start-Process -FilePath cmd.exe -ArgumentList @('/d', '/s', '/c', "`"$cmd`"") -WorkingDirectory $root -WindowStyle Hidden -PassThru
    $script:began = Get-Date
    $warm.Text = 'Stop warm-up'; Set-Badge 'WARMING' $amber
    Show-Warm; $timer.Start(); Update-State
})
# Focus on Play at the start (a focused list draws a white box).
$form.Add_Shown({ $form.ActiveControl = $play })
$form.Add_FormClosing({ if ($script:warming -and -not $script:warming.HasExited) { $stage.Text = 'Warm-up keeps running in the background.' } })

$gameBox.Text = $settings['game']
Fill-Profiles
Update-State
$form.ActiveControl = $play
if ($Snapshot) {
    # Shown off screen, drawn, closed.
    $form.StartPosition = 'Manual'; $form.Location = New-Object Drawing.Point(-4000, -4000)
    if ($env:VICTORY_LAUNCHER_SNAPSHOT_LOG -eq '1') { $showLog.Text = 'Hide log'; $out.Visible = $true; $form.ClientSize = New-Object Drawing.Size($W, $tall) }
    if ($env:VICTORY_LAUNCHER_SNAPSHOT_LINES) {
        $script:warmState = New-WarmState ([int]$env:VICTORY_LAUNCHER_SNAPSHOT_SAVES)
        foreach ($l in Get-Content -LiteralPath $env:VICTORY_LAUNCHER_SNAPSHOT_LINES) { [void](Update-WarmState $script:warmState $l); if ($l -notmatch '^progress: ') { $out.AppendText("$l`r`n") } }
        Show-Warm; $elapsed.Text = 'Elapsed 00:12:34'; Update-State
        if (-not $script:warmState.Finished) { Set-Badge 'WARMING' $amber; $warm.Text = 'Stop warm-up' }
    }
    $form.Show(); [Windows.Forms.Application]::DoEvents()
    $bmp = New-Object Drawing.Bitmap($form.Width, $form.Height); $form.DrawToBitmap($bmp, (New-Object Drawing.Rectangle(0, 0, $form.Width, $form.Height)))
    $bmp.Save($Snapshot, [Drawing.Imaging.ImageFormat]::Png); $form.Close(); exit 0
}
$form.Add_Shown({ if (-not $gameBox.Text -or -not (Test-Path -LiteralPath $gameBox.Text)) { Pick-Game }; Update-State })
[void]$form.ShowDialog()
