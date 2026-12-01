# Warm Up All Shaders, as scripts\launcher.ps1 runs it (its output goes to a log the launcher reads as it grows):
#   1. victory.exe preload <game folder>: every shader translated, then every pipeline built (it goes on where
#      it was when it was stopped);
#   2. with -Saves (save folders, see scripts\save-profiles.ps1, separated by |) and/or -Current: each save played for a while
#      by scripts\warm-saves.ps1, one after the other, so the pipelines those places need are made too.
#      Each save is copied first (saves\ and storage\ only) into the launcher's folder; warm-saves copies it
#      again for each step, so nothing a step writes reaches the save, your profiles or your own saves. Saves
#      done for this build are skipped the next time (warm\done.txt).
# The cache warmed is the one victory.exe plays with (`victory config`), with your F1 settings.
# A file named "stop" in the launcher's warm folder (the launcher's Stop) ends it: the preload at once (it
# resumes), a save's game closed as its close box does. The last line says how it ended:
#   stage: done | stage: stopped | stage: failed <why>
param(
    [Parameter(Mandatory)][string]$Victory,
    [Parameter(Mandatory)][string]$Game,
    [string]$Saves = '',
    [switch]$Current,
    # Only the saves (step 2).
    [switch]$SkipPreload,
    [string]$StreamlineDir = ''
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'save-profiles.ps1')
$lhome = Get-LauncherHome
$warm = Join-Path $lhome 'warm'
$stop = Join-Path $warm 'stop'
New-Item -ItemType Directory -Force $warm | Out-Null
if (Test-Path -LiteralPath $stop) { Remove-Item -LiteralPath $stop -Force }
function Stop-Asked { Test-Path -LiteralPath $stop }

try {
    if (-not $SkipPreload) {
    Write-Output 'stage: preload'
    $p = Start-Process -FilePath $Victory -ArgumentList @('preload', "`"$(Split-Path $Game)`"") -NoNewWindow -PassThru
    $handle = $p.Handle   # kept, so the exit code can be read after it ends
    while (-not $p.HasExited) {
        if (Stop-Asked) {
            Start-Process -FilePath taskkill -ArgumentList @('/T', '/F', '/PID', $p.Id) -WindowStyle Hidden -Wait
            Write-Output 'stage: stopped'
            exit 2
        }
        Start-Sleep -Milliseconds 500
    }
    $p.WaitForExit()
    if ($p.ExitCode -ne 0) { Write-Output "stage: failed the preload ended with exit code $($p.ExitCode) (see the log)"; exit 1 }
    }

    # The saves: copied out first.
    $sources = Join-Path $warm 'sources'
    if (Test-Path -LiteralPath $sources) { Remove-Item -LiteralPath $sources -Recurse -Force }
    $list = New-Object System.Collections.Generic.List[string]
    $config = & $Victory config 2>&1 | Out-String
    $cache = if ($config -match '(?m)^cache_dir\s*:\s*(.+?)\s*$') { $Matches[1] } else { $null }
    $data = if ($config -match '(?m)^data_dir\s*:\s*(.+?)\s*$') { $Matches[1] } else { $null }
    if ($Current -and $data -and (Test-Path -LiteralPath $data)) {
        $to = Join-Path $sources 'Current\data'
        Copy-SaveData $data $to
        if (Get-ChildItem -LiteralPath $to -Directory) { $list.Add($to) }
    }
    foreach ($s in @($Saves -split '\|' | Where-Object { $_ })) {
        $root = Find-DataRoot $s
        if (-not $root) { Write-Output "no save in $s (skipped)"; continue }
        $to = Join-Path $sources ((Split-Path $s -Leaf) + '\data')
        Copy-SaveData $root $to
        $list.Add($to)
    }
    Write-Output "stage: saves $($list.Count)"
    if ($list.Count -gt 0) {
        if (-not $cache) { Write-Output 'stage: failed victory.exe config named no cache folder'; exit 1 }
        $home0 = if ($env:VICTORY_HOME) { $env:VICTORY_HOME } else { Join-Path $env:LOCALAPPDATA 'victory' }
        $key = (Get-FileHash -LiteralPath $Victory -Algorithm SHA256).Hash.Substring(0, 16)
        $wargs = @{
            Exe = $Game; Victory = $Victory; CacheDir = $cache; WorkDir = (Join-Path $warm 'steps'); Saves = $list.ToArray()
            StopFile = $stop; DoneFile = (Join-Path $warm 'done.txt'); DoneKey = $key
            SettingsFrom = (Join-Path $home0 'victory-settings.txt'); AllowDefaultCache = $true
        }
        if ($StreamlineDir) { $wargs.StreamlineDir = $StreamlineDir }
        # In this process (its lines are this log's); what it throws ends the run as failed.
        & (Join-Path $PSScriptRoot 'warm-saves.ps1') @wargs
    }
    if (Stop-Asked) { Write-Output 'stage: stopped'; exit 2 }
    Write-Output 'stage: done'
    exit 0
} catch {
    Write-Output "stage: failed $($_.Exception.Message)"
    exit 1
}
