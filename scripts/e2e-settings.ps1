# End-to-end check of the settings on a real desktop. Run 1 starts toastdeck --demo, chooses
# sound off, 10 seconds, the top-left corner and the Capella tone from the tray menu, reads the settings file,
# checks that the overlay sits at the top-left of the work area, waits for the demo cards to
# expire, and quits. Run 2 starts toastdeck --demo again with no --corner and checks that the
# saved corner is used, then quits.
# The settings go to a temporary folder (TOASTDECK_SETTINGS_DIR), menu id 1004 (start with
# Windows) is never sent, and nothing touches %APPDATA% or the Run key. Only processes this
# script started are stopped.
# Output: PASS settings saved, applied and restored (exit 0), FAIL <reason> (exit 1).
# Windows PowerShell 5 compatible.

[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'

$TrayClass = 'ToastdeckTray'
$OverlayClass = 'ToastdeckOverlay'
$WmCommand = 0x0111
# Menu ids from src/tray/menu.rs: sound is 1006, durations start at 1100 (10 seconds is the
# first choice), corners start at 1200 in Corner::ALL order (top-left is the first corner).
$IdQuit = 1003
$IdSound = 1006
$IdDurationTenSeconds = 1100
$IdCornerBase = 1200
$IdCornerTopLeft = $IdCornerBase + 0
# Tone ids start at 1300 in Tone::ALL order; Capella is the thirteenth tone (index 12).
$IdToneBase = 1300
$IdToneCapella = $IdToneBase + 12

# The window keeps a 16 DIP margin from the work-area edge; allow a few pixels of slack on top
# of it for rounding at fractional DPI scales (the same rule as e2e-overlay.ps1).
$MarginDips = 16
$Slack = 6

$Repo = Split-Path -Parent $PSScriptRoot

if (-not ('ToastdeckSettingsNative' -as [type])) {
    Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class ToastdeckSettingsNative {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern uint GetDpiForSystem();
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string cls, string title);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowExW(IntPtr parent, IntPtr childAfter, string cls, string title);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr wparam, IntPtr lparam);

    // HWND_MESSAGE is -3: the search covers only message-only windows.
    static readonly IntPtr MessageOnly = new IntPtr(-3);

    // The message-only window of class cls as a number; zero when there is none.
    public static long FindTray(string cls) {
        return FindWindowExW(MessageOnly, IntPtr.Zero, cls, null).ToInt64();
    }

    public static void Send(long hwnd, uint msg, long wparam) {
        SendMessageW(new IntPtr(hwnd), msg, new IntPtr(wparam), IntPtr.Zero);
    }

    // Returns false when there is no visible window of this class.
    public static bool FindVisible(string cls, out RECT rect) {
        rect = new RECT();
        IntPtr hwnd = FindWindowW(cls, null);
        if (hwnd == IntPtr.Zero || !IsWindowVisible(hwnd)) { return false; }
        return GetWindowRect(hwnd, out rect);
    }
}
'@
}

# Must run before System.Windows.Forms is loaded, so every coordinate is a physical pixel.
[void][ToastdeckSettingsNative]::SetProcessDPIAware()
Add-Type -AssemblyName System.Windows.Forms

# Returns the problem with a top-left overlay rectangle, or an empty string when it is at the corner.
function Get-TopLeftProblem($Rect) {
    $work = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
    $scale = [ToastdeckSettingsNative]::GetDpiForSystem() / 96.0
    $edge = [int][Math]::Round($MarginDips * $scale) + $Slack
    $problems = @()
    if ([Math]::Abs($Rect.Left - $work.Left) -gt $edge) { $problems += "left edge $($Rect.Left) is not near $($work.Left)" }
    if ([Math]::Abs($Rect.Top - $work.Top) -gt $edge) { $problems += "top edge $($Rect.Top) is not near $($work.Top)" }
    return ($problems -join '; ')
}

# Waits up to 5 s for the tray window; returns its number, or zero.
function Wait-Tray($Process) {
    for ($i = 0; $i -lt 20; $i++) {
        Start-Sleep -Milliseconds 250
        if ($Process.HasExited) { return [long]0 }
        $tray = [ToastdeckSettingsNative]::FindTray($TrayClass)
        if ($tray -ne 0) { return $tray }
    }
    return [long]0
}

# Waits up to 5 s for a visible overlay window; returns its rectangle, or $null.
function Wait-Overlay($Process) {
    $rect = New-Object -TypeName ToastdeckSettingsNative+RECT
    for ($i = 0; $i -lt 20; $i++) {
        Start-Sleep -Milliseconds 250
        if ($Process.HasExited) { return $null }
        if ([ToastdeckSettingsNative]::FindVisible($OverlayClass, [ref]$rect)) { return $rect }
    }
    return $null
}

# Waits up to $Seconds for the overlay window to become invisible; true when it did.
function Wait-Hidden([int]$Seconds) {
    $rect = New-Object -TypeName ToastdeckSettingsNative+RECT
    for ($i = 0; $i -lt ($Seconds * 4); $i++) {
        if (-not [ToastdeckSettingsNative]::FindVisible($OverlayClass, [ref]$rect)) { return $true }
        Start-Sleep -Milliseconds 250
    }
    return $false
}

function Invoke-SettingsCheck([string]$Exe, [string]$SettingsFile) {
    # Processes started by this script; only these are ever stopped.
    $started = New-Object System.Collections.ArrayList
    try {
        Write-Host 'run 1: start toastdeck --demo with no --corner'
        $first = Start-Process -FilePath $Exe -ArgumentList '--demo' -PassThru
        [void]$started.Add($first)
        $tray = Wait-Tray $first
        if ($tray -eq 0) { return "FAIL run 1: no window of class $TrayClass within 5 s" }

        Write-Host "run 1: menu sound off ($IdSound), 10 seconds ($IdDurationTenSeconds), top-left ($IdCornerTopLeft), Capella tone ($IdToneCapella)"
        [ToastdeckSettingsNative]::Send($tray, $WmCommand, $IdSound)
        [ToastdeckSettingsNative]::Send($tray, $WmCommand, $IdDurationTenSeconds)
        [ToastdeckSettingsNative]::Send($tray, $WmCommand, $IdCornerTopLeft)
        [ToastdeckSettingsNative]::Send($tray, $WmCommand, $IdToneCapella)
        Start-Sleep -Milliseconds 300
        if ($first.HasExited) { return "FAIL run 1: toastdeck exited with code $($first.ExitCode) after the menu commands" }

        Write-Host 'run 1: the settings file holds the four choices'
        if (-not (Test-Path -LiteralPath $SettingsFile)) { return "FAIL run 1: no settings file was written to $SettingsFile" }
        $saved = @(Get-Content -LiteralPath $SettingsFile)
        foreach ($expected in @('sound=false', 'card_duration=10s', 'corner=top-left', 'tone=capella')) {
            if ($saved -notcontains $expected) { return "FAIL run 1: the settings file lacks $expected" }
        }
        if ($saved -contains 'start_with_windows=true') { return 'FAIL run 1: the settings file turns start with Windows on' }

        Write-Host 'run 1: the overlay sits at the top-left of the work area'
        $rect = Wait-Overlay $first
        if ($null -eq $rect) { return 'FAIL run 1: no visible window of class ToastdeckOverlay within 5 s' }
        $problem = Get-TopLeftProblem $rect
        if ($problem -ne '') {
            return "FAIL run 1: overlay window at $($rect.Left),$($rect.Top)-$($rect.Right),$($rect.Bottom): $problem"
        }

        Write-Host 'run 1: the demo cards expire after 10 s; waiting up to 20 s for the overlay to hide'
        if (-not (Wait-Hidden 20)) { return 'FAIL run 1: the overlay is still visible 20 s after the demo cards arrived' }

        Write-Host 'run 1: Quit (id 1003); the app must exit within 5 s'
        [ToastdeckSettingsNative]::Send($tray, $WmCommand, $IdQuit)
        if (-not $first.WaitForExit(5000)) { return 'FAIL run 1: the app did not exit within 5 s after Quit' }

        Write-Host 'run 2: start toastdeck --demo with no --corner; the saved corner must be used'
        $second = Start-Process -FilePath $Exe -ArgumentList '--demo' -PassThru
        [void]$started.Add($second)
        $tray2 = Wait-Tray $second
        if ($tray2 -eq 0) { return "FAIL run 2: no window of class $TrayClass within 5 s" }
        $rect2 = Wait-Overlay $second
        if ($null -eq $rect2) { return 'FAIL run 2: no visible window of class ToastdeckOverlay within 5 s' }
        $problem2 = Get-TopLeftProblem $rect2
        if ($problem2 -ne '') {
            return "FAIL run 2: overlay window at $($rect2.Left),$($rect2.Top)-$($rect2.Right),$($rect2.Bottom): $problem2"
        }

        Write-Host 'run 2: Quit (id 1003); the app must exit within 5 s'
        [ToastdeckSettingsNative]::Send($tray2, $WmCommand, $IdQuit)
        if (-not $second.WaitForExit(5000)) { return 'FAIL run 2: the app did not exit within 5 s after Quit' }

        return 'PASS settings saved, applied and restored'
    }
    finally {
        foreach ($process in $started) {
            try {
                if (-not $process.HasExited) {
                    Stop-Process -Id $process.Id -Force
                    [void]$process.WaitForExit(5000)
                    Write-Host "WARN process $($process.Id) was still running and was stopped"
                }
            }
            catch {
                # The process may already have exited.
            }
        }
    }
}

Write-Host 'step 1: refuse when a tray window already exists'
if ([ToastdeckSettingsNative]::FindTray($TrayClass) -ne 0) {
    Write-Output "FAIL a window of class $TrayClass already exists; a toastdeck is running. Stop it first; this script does not touch it."
    exit 1
}

# The settings of every process this script starts go to a folder that only this script uses.
$SettingsDir = Join-Path ([System.IO.Path]::GetTempPath()) ('toastdeck-e2e-settings-' + [guid]::NewGuid().ToString('N'))
$previousSettingsDir = $env:TOASTDECK_SETTINGS_DIR
$env:TOASTDECK_SETTINGS_DIR = $SettingsDir
$SettingsFile = Join-Path $SettingsDir 'settings.txt'

try {
    Push-Location $Repo
    try {
        Write-Host 'step 2: build with cargo build --locked'
        $buildLog = Join-Path ([System.IO.Path]::GetTempPath()) ('toastdeck-settings-build-' + [guid]::NewGuid().ToString('N') + '.txt')
        # cargo writes progress to stderr; under 'Stop' Windows PowerShell 5 turns that into an error.
        $previousPreference = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        & cargo build --locked *> $buildLog
        $buildExit = $LASTEXITCODE
        $ErrorActionPreference = $previousPreference
        if ($buildExit -ne 0) {
            Get-Content -LiteralPath $buildLog | Select-Object -Last 30 | ForEach-Object { Write-Output $_ }
            Write-Output 'FAIL build cargo build --locked failed'
            Remove-Item -LiteralPath $buildLog -ErrorAction SilentlyContinue
            exit 1
        }
        Remove-Item -LiteralPath $buildLog -ErrorAction SilentlyContinue
    }
    finally {
        Pop-Location
    }

    $targetDir = if ($env:CARGO_TARGET_DIR) { [System.IO.Path]::Combine($Repo, $env:CARGO_TARGET_DIR) } else { Join-Path $Repo 'target' }
    $exe = Join-Path $targetDir 'debug\toastdeck.exe'
    if (-not (Test-Path -LiteralPath $exe)) {
        Write-Output "FAIL build toastdeck.exe not found at $exe"
        exit 1
    }

    $line = Invoke-SettingsCheck $exe $SettingsFile
    Write-Output $line
    if ($line.StartsWith('PASS')) { $code = 0 } else { $code = 1 }
}
finally {
    # The variable belongs to the caller's session, so it gets its old value back.
    $env:TOASTDECK_SETTINGS_DIR = $previousSettingsDir
    Remove-Item -LiteralPath $SettingsDir -Recurse -Force -ErrorAction SilentlyContinue
}
exit $code
