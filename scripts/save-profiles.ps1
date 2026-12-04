# Save profiles for scripts\launcher.ps1 and scripts\warm-all.ps1 (dot-sourced; tests read it too).
#
# A save is a folder in saves\ beside Launcher.cmd, in any of the layouts saves are passed around in:
#   saves\Mandy\7952987A\saves\...            (a data folder's contents)
#   saves\Mandy\data\7952987A\saves\...       (a run's folder)
#   saves\Mandy\Mandy Save\victory\data\7952987A\saves\...   (a downloaded zip, unpacked)
# Its data root is the folder holding the title folder (the one with saves\ in it); the shortest one wins.
#
# Playing a profile never swaps or touches your own saves (%LOCALAPPDATA%\victory\data): the first time, the
# save is copied into the launcher's own folder (%LOCALAPPDATA%\victory-launcher\profiles\<name>\data; only
# each title folder's saves\ and storage\, no crash dumps or telemetry), and the game is started with
# VICTORY_DATA_DIR naming that copy. What you play there stays there, for the next start of that profile.
# Reset copies it afresh, after moving the old copy to profiles\<name>.backup-<date>-<time>.
# VICTORY_LAUNCHER_HOME names another folder for all of this (tests use it).

function Get-LauncherHome {
    if ($env:VICTORY_LAUNCHER_HOME) { return $env:VICTORY_LAUNCHER_HOME }
    Join-Path $env:LOCALAPPDATA 'victory-launcher'
}

# The data root inside a save folder, or $null.
function Find-DataRoot([string]$folder) {
    if (-not (Test-Path -LiteralPath $folder -PathType Container)) { return $null }
    $found = Get-ChildItem -LiteralPath $folder -Directory -Recurse -Filter 'saves' -ErrorAction SilentlyContinue |
        Where-Object { $_.Parent -and $_.Parent.Parent } |
        ForEach-Object { $_.Parent.Parent.FullName } | Sort-Object Length | Select-Object -First 1
    if ($found) { return $found }
    return $null
}

# The saves in $savesDir: objects with Name and Root.
function Get-SaveProfiles([string]$savesDir) {
    if (-not (Test-Path -LiteralPath $savesDir -PathType Container)) { return @() }
    @(Get-ChildItem -LiteralPath $savesDir -Directory | Sort-Object Name | ForEach-Object {
        $root = Find-DataRoot $_.FullName
        if ($root) { [pscustomobject]@{ Name = $_.Name; Root = $root } }
    })
}

# Copies a data root's title folders (saves\ and storage\ only) into $to, which must not exist yet.
function Copy-SaveData([string]$root, [string]$to) {
    if (Test-Path -LiteralPath $to) { throw "$to exists already" }
    New-Item -ItemType Directory -Force $to | Out-Null
    foreach ($title in Get-ChildItem -LiteralPath $root -Directory) {
        if (-not (Test-Path -LiteralPath (Join-Path $title.FullName 'saves') -PathType Container)) { continue }
        foreach ($part in 'saves', 'storage') {
            $from = Join-Path $title.FullName $part
            if (Test-Path -LiteralPath $from -PathType Container) {
                $dest = Join-Path $to $title.Name
                New-Item -ItemType Directory -Force $dest | Out-Null
                Copy-Item -LiteralPath $from -Destination $dest -Recurse
            }
        }
    }
}

function Get-ProfileData([string]$name) { Join-Path (Join-Path (Get-LauncherHome) 'profiles') (Join-Path $name 'data') }

# The profile's data folder, copied from its save the first time.
function Use-SaveProfile($save) {
    $data = Get-ProfileData $save.Name
    if (-not (Test-Path -LiteralPath $data)) { Copy-SaveData $save.Root $data }
    $data
}

# Moves the profile's copy aside (profiles\<name>.backup-<date>-<time>) and copies the save afresh.
function Reset-SaveProfile($save) {
    $dir = Split-Path (Get-ProfileData $save.Name) -Parent
    $backup = $null
    if (Test-Path -LiteralPath $dir) {
        $backup = '{0}.backup-{1:yyyyMMdd-HHmmss}' -f $dir, (Get-Date)
        Move-Item -LiteralPath $dir -Destination $backup
    }
    [void](Use-SaveProfile $save)
    $backup
}
