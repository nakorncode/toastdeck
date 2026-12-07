# End-to-end check of the tray icon on a real desktop: starts toastdeck with no arguments,
# finds its message-only tray window, reads the icon rectangle, starts a second copy (it must
# exit with code 0 while the first keeps running), sends Clear all (the app keeps running) and
# Quit (the app exits and the icon goes away). Only processes this script started are stopped.
# Output: PASS tray icon at <rect> (exit 0), FAIL <reason> (exit 1).
# Windows PowerShell 5 compatible.

[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'

# Settings go to a temporary folder, so the owner's real settings file and Run key are never touched.
$SettingsDir = Join-Path ([System.IO.Path]::GetTempPath()) ('toastdeck-e2e-tray-' + [guid]::NewGuid().ToString('N'))

$TrayClass = 'ToastdeckTray'
$IconId = 1
$WmCommand = 0x0111
$IdClearAll = 1002
$IdQuit = 1003

$Repo = Split-Path -Parent $PSScriptRoot

if (-not ('ToastdeckTrayNative' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class ToastdeckTrayNative {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    [StructLayout(LayoutKind.Sequential)]
    struct NOTIFYICONIDENTIFIER {
        public uint cbSize;
        public IntPtr hWnd;
        public uint uID;
        public Guid guidItem;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern IntPtr FindWindowExW(IntPtr parent, IntPtr childAfter, string cls, string title);
    [DllImport("user32.dll")]
    static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr wparam, IntPtr lparam);
    [DllImport("shell32.dll")]
    static extern int Shell_NotifyIconGetRect(ref NOTIFYICONIDENTIFIER identifier, out RECT rect);

    // HWND_MESSAGE is -3: the search covers only message-only windows.
    static readonly IntPtr MessageOnly = new IntPtr(-3);

    // The message-only window of class cls as a number; zero when there is none.
    public static long FindTray(string cls) {
        return FindWindowExW(MessageOnly, IntPtr.Zero, cls, null).ToInt64();
    }

    public static void Send(long hwnd, uint msg, long wparam) {
        SendMessageW(new IntPtr(hwnd), msg, new IntPtr(wparam), IntPtr.Zero);
    }

    // Returns the HRESULT; zero means the rectangle was written.
    public static int IconRect(long hwnd, uint uid, out RECT rect) {
        NOTIFYICONIDENTIFIER identifier = new NOTIFYICONIDENTIFIER();
        identifier.cbSize = (uint)Marshal.SizeOf(typeof(NOTIFYICONIDENTIFIER));
        identifier.hWnd = new IntPtr(hwnd);
        identifier.uID = uid;
        return Shell_NotifyIconGetRect(ref identifier, out rect);
    }
}
'@
}

function Invoke-TrayCheck([string]$Exe) {
    # Processes started by this script; only these are ever stopped.
    $started = New-Object System.Collections.ArrayList
    try {
        Write-Host 'step 3: start toastdeck.exe with no arguments'
        $first = Start-Process -FilePath $Exe -PassThru
        [void]$started.Add($first)

        Write-Host 'step 4: wait up to 5 s for the tray window'
        $tray = [long]0
        for ($i = 0; $i -lt 20 -and $tray -eq 0; $i++) {
            Start-Sleep -Milliseconds 250
            if ($first.HasExited) {
                return "FAIL toastdeck exited with code $($first.ExitCode) before the tray window appeared"
            }
            $tray = [ToastdeckTrayNative]::FindTray($TrayClass)
        }
        if ($tray -eq 0) {
            return "FAIL no window of class $TrayClass within 5 s"
        }

        Write-Host 'step 5: read the icon rectangle'
        $rect = New-Object -TypeName ToastdeckTrayNative+RECT
        $hr = [ToastdeckTrayNative]::IconRect($tray, $IconId, [ref]$rect)
        if ($hr -ne 0) {
            return ('FAIL Shell_NotifyIconGetRect failed with HRESULT 0x{0:X8}' -f $hr)
        }
        if ($rect.Right -le $rect.Left -or $rect.Bottom -le $rect.Top) {
            return "FAIL the icon rectangle is empty ($($rect.Left),$($rect.Top)-$($rect.Right),$($rect.Bottom))"
        }
        $rectText = "$($rect.Left),$($rect.Top)-$($rect.Right),$($rect.Bottom)"
        Write-Host "icon rectangle $rectText"

        Write-Host 'step 6: start a second copy; it must exit with code 0 while the first runs'
        $second = Start-Process -FilePath $Exe -PassThru
        [void]$started.Add($second)
        if (-not $second.WaitForExit(5000)) {
            return 'FAIL the second copy did not exit within 5 s'
        }
        if ($second.ExitCode -ne 0) {
            return "FAIL the second copy exited with code $($second.ExitCode), expected 0"
        }
        if ($first.HasExited) {
            return 'FAIL the first copy exited when the second copy started'
        }

        Write-Host 'step 7: Clear all; the app must keep running'
        [ToastdeckTrayNative]::Send($tray, $WmCommand, $IdClearAll)
        Start-Sleep -Milliseconds 500
        if ($first.HasExited) {
            return "FAIL the app exited after Clear all with code $($first.ExitCode)"
        }

        Write-Host 'step 8: Quit; the app must exit within 5 s'
        [ToastdeckTrayNative]::Send($tray, $WmCommand, $IdQuit)
        if (-not $first.WaitForExit(5000)) {
            return 'FAIL the app did not exit within 5 s after Quit'
        }

        Write-Host 'step 9: the tray window and the icon must be gone'
        if ([ToastdeckTrayNative]::FindTray($TrayClass) -ne 0) {
            return "FAIL the window of class $TrayClass still exists after Quit"
        }
        $gone = New-Object -TypeName ToastdeckTrayNative+RECT
        $goneHr = [ToastdeckTrayNative]::IconRect($tray, $IconId, [ref]$gone)
        if ($goneHr -eq 0) {
            return 'FAIL the icon still has a rectangle after Quit'
        }

        Write-Host 'step 10: the log in the temporary folder must hold a start line and a stop line'
        $logPath = Join-Path $env:TOASTDECK_SETTINGS_DIR 'toastdeck.log'
        if (-not (Test-Path -LiteralPath $logPath)) {
            return "FAIL the log $logPath is missing"
        }
        $logLines = @(Get-Content -LiteralPath $logPath)
        if (@($logLines | Where-Object { $_ -match ' started, version ' }).Count -eq 0) {
            return 'FAIL the log has no start line'
        }
        if (@($logLines | Where-Object { $_ -match ' stopped$' }).Count -eq 0) {
            return 'FAIL the log has no stop line'
        }

        return "PASS tray icon at $rectText"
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
if ([ToastdeckTrayNative]::FindTray($TrayClass) -ne 0) {
    Write-Output "FAIL a window of class $TrayClass already exists; a toastdeck is running. Stop it first; this script does not touch it."
    exit 1
}

Push-Location $Repo
try {
    Write-Host 'step 2: build with cargo build --locked'
    $buildLog = Join-Path ([System.IO.Path]::GetTempPath()) ('toastdeck-tray-build-' + [guid]::NewGuid().ToString('N') + '.txt')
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

$previousSettingsDir = $env:TOASTDECK_SETTINGS_DIR
$env:TOASTDECK_SETTINGS_DIR = $SettingsDir
try {
    $line = Invoke-TrayCheck $exe
}
finally {
    # The variable belongs to the caller's session, so it gets its old value back.
    $env:TOASTDECK_SETTINGS_DIR = $previousSettingsDir
    Remove-Item -LiteralPath $SettingsDir -Recurse -Force -ErrorAction SilentlyContinue
}
Write-Output $line
if ($line.StartsWith('PASS')) { exit 0 }
exit 1
