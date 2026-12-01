# set-pagefile.ps1: gives Windows a page file big enough to load a save (the launcher's "Fix it" button).
# Loading a save takes 23-27 GB of commit (RAM plus page file), about 8 GB of it within seconds as the world
# appears; on a 16 GB PC with a small or growing page file the game closes on the black screen after the
# loading screen. This sets a fixed page file on drive C: of -SizeMB (initial and maximum), so it is there
# at once instead of growing too late. Needs administrator rights (the launcher asks Windows for them) and a
# restart to take effect. Nothing else is changed.
#
#   set-pagefile.ps1 -SizeMB 16384            set it (as administrator)
#   set-pagefile.ps1 -SizeMB 16384 -DryRun    only say what would be done
param([Parameter(Mandatory)][ValidateRange(4096, 131072)][int]$SizeMB, [switch]$DryRun)
$ErrorActionPreference = 'Stop'

function Say([string]$t) { Write-Host $t }
try {
    $cs = Get-CimInstance Win32_ComputerSystem
    $settings = @(Get-CimInstance Win32_PageFileSetting)
    $current = if ($cs.AutomaticManagedPagefile) { 'managed by Windows' }
               elseif ($settings.Count) { ($settings | ForEach-Object { "$($_.Name) $($_.InitialSize)-$($_.MaximumSize) MB" }) -join ', ' }
               else { 'none' }
    $freeGb = [math]::Round((Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'").FreeSpace / 1GB, 1)
    Say "Page file now: $current. Free on C: $freeGb GB."
    # Room for the page file and 5 GB besides, on top of what an existing page file on C: already holds.
    $onC = @($settings | Where-Object { $_.Name -like 'C:*' } | ForEach-Object { $_.InitialSize }) | Measure-Object -Sum
    if (($freeGb * 1024) + [double]$onC.Sum -lt $SizeMB + 5120) {
        throw "Drive C: has $freeGb GB free; a $([math]::Round($SizeMB / 1024)) GB page file needs about $([math]::Round($SizeMB / 1024) + 5) GB. Free some space and try again."
    }
    if ($DryRun) {
        Say "Would set: automatic page file off, C:\pagefile.sys $SizeMB-$SizeMB MB (dry run: nothing changed)."
        exit 0
    }
    $admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    if (-not $admin) { throw 'This needs administrator rights (start it from the launcher, which asks Windows for them).' }
    if ($cs.AutomaticManagedPagefile) {
        Set-CimInstance -InputObject $cs -Property @{ AutomaticManagedPagefile = $false }
    }
    $c = Get-CimInstance Win32_PageFileSetting | Where-Object { $_.Name -like 'C:*' } | Select-Object -First 1
    if (-not $c) { $c = New-CimInstance -ClassName Win32_PageFileSetting -Property @{ Name = 'C:\pagefile.sys' } }
    Set-CimInstance -InputObject $c -Property @{ InitialSize = [uint32]$SizeMB; MaximumSize = [uint32]$SizeMB }
    Say "Done: C:\pagefile.sys is now $SizeMB MB. Restart Windows for it to take effect."
    exit 0
} catch {
    Say "Could not set the page file: $($_.Exception.Message)"
    exit 1
}
