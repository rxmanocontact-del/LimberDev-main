# The launcher's reading of a warm-up's output (dot-sourced by scripts\launcher.ps1; tests read it too).
#
# Lines it knows, from victory.exe preload, scripts\warm-saves.ps1 and scripts\warm-all.ps1:
#   progress: shaders <done> / <found last time> (<p>%), <n> in the cache  -> 0-25 % of the preload
#   progress: files <MB read> / <MB> (<p>%), <n> shaders in the cache      (the first preload: no total yet)
#   progress: pipelines <made> / <to make> (<p>%)                  -> 25-80 %
#   progress: library <stored> / <to store> (<p>%)                 -> 80-100 %
#   stage: saves <count>                                           -> the saves after the preload
#   progress: save <n> / <count>, <name>, loading <s> s | in world <s> / <of> s | ...
#   stage: done | stage: stopped | stage: failed <why>
# With saves to warm the preload is the first 70 % of the bar and the saves the last 30 %.
# Everything is ASCII here: Windows PowerShell 5.1 reads a script without a byte-order mark as ANSI.

$script:Dash = [string][char]0x2014

function New-WarmState([int]$Saves = 0) {
    @{ Stage = 'Starting'; Detail = ''; Percent = 0.0; Saves = $Saves; Done = 0; Total = 0; Unit = ''; Save = ''; Finished = ''; Kind = '' }
}

function Format-N([long]$n) { $n.ToString('N0', [Globalization.CultureInfo]::InvariantCulture) }

# Updates $s from one line of output; returns $true if it changed anything.
function Update-WarmState($s, [string]$line) {
    $line = ($line -replace '\x1b\[[0-9;]*m', '').Trim()
    $pre = if ($s.Saves -gt 0) { 0.70 } else { 1.0 }
    if ($line -match '^progress: (shaders|files|pipelines|library) (\d+) / (\d+) \((\d+)%\)(?:, (.*))?$') {
        $kind = $Matches[1]; $d = [long]$Matches[2]; $t = [long]$Matches[3]; $p = [double]$Matches[4] / 100
        $more = $Matches[5]
        switch ($kind) {
            'shaders' {
                $s.Stage = 'Translating shaders'; $s.Unit = 'shaders translated'
                $s.Detail = "$(Format-N $d) / $(Format-N $t) shaders translated ($([int]($p * 100))%)" + $(if ($more) { ", $more" } else { '' })
                $s.Percent = 100 * $pre * (0.25 * $p)
            }
            'files' {
                $s.Stage = 'Translating shaders (first preload)'; $s.Unit = 'MB of game files read'
                $s.Detail = "$(Format-N $d) / $(Format-N $t) MB of game files read" + $(if ($more) { ", $more" } else { '' })
                $s.Percent = 100 * $pre * (0.25 * $p)
            }
            'pipelines' {
                $s.Stage = 'Building pipelines'; $s.Unit = 'pipelines built'
                $s.Detail = "$(Format-N $d) / $(Format-N $t) pipelines built ($([int]($p * 100))%)"
                $s.Percent = 100 * $pre * (0.25 + 0.55 * $p)
            }
            'library' {
                $s.Stage = 'Storing pipelines'; $s.Unit = 'pipelines stored'
                $s.Detail = "$(Format-N $d) / $(Format-N $t) pipelines stored in the library ($([int]($p * 100))%)"
                $s.Percent = 100 * $pre * (0.80 + 0.20 * $p)
            }
        }
        $s.Kind = $kind; $s.Done = $d; $s.Total = $t
        return $true
    }
    if ($line -match '^stage: saves (\d+)') {
        $s.Saves = [int]$Matches[1]
        if ($s.Saves -gt 0) { $s.Stage = 'Warming saves'; $s.Percent = 70.0 }
        return $true
    }
    if ($line -match '^progress: save (\d+) / (\d+), ([^,]+), (.*)$') {
        $n = [int]$Matches[1]; $count = [math]::Max(1, [int]$Matches[2]); $name = $Matches[3]; $what = $Matches[4]
        $s.Saves = $count; $s.Save = $name; $s.Kind = 'save'; $s.Done = $n; $s.Total = $count; $s.Unit = 'saves'
        $frac = 0.0
        if ($what -match '^loading (\d+) s') { $frac = [math]::Min(0.4, [double]$Matches[1] / 300) }
        elseif ($what -match '^in world (\d+) / (\d+) s') { $frac = 0.4 + 0.6 * [math]::Min(1.0, [double]$Matches[1] / [math]::Max(1, [double]$Matches[2])) }
        elseif ($what -match '^(closing|warmed before)') { $frac = 1.0 }
        $s.Stage = "Warming save $n of $count $script:Dash $name"
        $s.Detail = $what
        $s.Percent = 70.0 + 30.0 * (($n - 1) + $frac) / $count
        return $true
    }
    if ($line -match '^stage: done') {
        $s.Finished = 'done'; $s.Percent = 100.0
        $s.Stage = "Warm-up complete $script:Dash ready to play"; $s.Detail = ''
        return $true
    }
    if ($line -match '^stage: stopped') {
        $s.Finished = 'stopped'
        $at = if ($s.Total -gt 0) { "$(Format-N $s.Done) / $(Format-N $s.Total) $($s.Unit)" } else { 'the start' }
        $s.Stage = "Paused at $at $script:Dash click Warm Up All Shaders to resume"
        return $true
    }
    if ($line -match '^stage: failed (.*)$') {
        $s.Finished = 'failed'; $s.Stage = "Warm-up stopped: $($Matches[1])"
        return $true
    }
    return $false
}
