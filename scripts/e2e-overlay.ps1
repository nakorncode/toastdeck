# End-to-end check of the overlay corners: starts toastdeck --demo --corner <name>,
# finds the overlay window, checks that it is visible and sits in the chosen corner of
# the work area, and saves a screenshot for a human to look at.
# A screen can show anything (a game, a video), so the check reads the window rectangle
# instead of comparing pixels.
# Output: PASS <corner> <png path> (exit 0), FAIL <corner> <reason> (exit 1).
# Windows PowerShell 5 compatible.

[CmdletBinding()]
param(
    [ValidateSet('top-left', 'top-right', 'bottom-left', 'bottom-right')]
    [string]$Corner = 'bottom-right',
    [ValidateSet('system', 'light', 'dark')]
    [string]$Theme = 'system',
    [switch]$All
)

$ErrorActionPreference = 'Stop'

# Settings go to a temporary folder, so the owner's real settings file and Run key are never touched.
$SettingsDir = Join-Path ([System.IO.Path]::GetTempPath()) ('toastdeck-e2e-overlay-' + [guid]::NewGuid().ToString('N'))

# The window keeps a 16 DIP margin from the work-area edge; allow a few pixels of slack
# on top of it for rounding at fractional DPI scales.
$MarginDips = 16
$Slack = 6
$WindowClass = 'ToastdeckOverlay'
$TrayClass = 'ToastdeckTray'

$Repo = Split-Path -Parent $PSScriptRoot

if (-not ('ToastdeckNative' -as [type])) {
    Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;

public static class ToastdeckNative {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr hwnd);
    [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr hwnd, IntPtr dc);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string cls, string title);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr hwnd, uint msg, IntPtr wparam, IntPtr lparam);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
    [DllImport("user32.dll")] public static extern uint GetDpiForSystem();
    [DllImport("gdi32.dll")] static extern bool BitBlt(IntPtr dest, int x, int y, int w, int h, IntPtr src, int sx, int sy, int rop);

    // SRCCOPY | CAPTUREBLT, so layered windows are included.
    const int Rop = 0x00CC0020 | 0x40000000;

    public static Bitmap Capture(int x, int y, int width, int height) {
        Bitmap bitmap = new Bitmap(width, height);
        using (Graphics graphics = Graphics.FromImage(bitmap)) {
            IntPtr dest = graphics.GetHdc();
            IntPtr screen = GetDC(IntPtr.Zero);
            try {
                BitBlt(dest, 0, 0, width, height, screen, x, y, Rop);
            } finally {
                ReleaseDC(IntPtr.Zero, screen);
                graphics.ReleaseHdc(dest);
            }
        }
        return bitmap;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowExW(IntPtr parent, IntPtr childAfter, string cls, string title);

    // HWND_MESSAGE is -3: the search covers only message-only windows.
    public static bool HasMessageWindow(string cls) {
        return FindWindowExW(new IntPtr(-3), IntPtr.Zero, cls, null) != IntPtr.Zero;
    }

    // Asks the window of this class to close (WM_CLOSE); false when there is none.
    public static bool Close(string cls) {
        IntPtr hwnd = FindWindowW(cls, null);
        return hwnd != IntPtr.Zero && PostMessageW(hwnd, 0x0010, IntPtr.Zero, IntPtr.Zero);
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
[void][ToastdeckNative]::SetProcessDPIAware()
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms

function Test-Corner([string]$Name, [string]$Exe) {
    $process = $null
    $shot = $null
    try {
        $probe = New-Object -TypeName ToastdeckNative+RECT
        # The tray window exists even while the overlay is hidden. The cleanup below closes
        # the overlay by class name, so a running toastdeck must stop the check here.
        if ([ToastdeckNative]::HasMessageWindow($TrayClass) -or [ToastdeckNative]::FindVisible($WindowClass, [ref]$probe)) {
            return "FAIL $Name toastdeck is already running; stop it first"
        }
        $process = Start-Process -FilePath $Exe -ArgumentList '--demo', '--corner', $Name -PassThru
        $rect = New-Object -TypeName ToastdeckNative+RECT
        $found = $false
        for ($i = 0; $i -lt 20 -and -not $found; $i++) {
            Start-Sleep -Milliseconds 250
            $found = [ToastdeckNative]::FindVisible($WindowClass, [ref]$rect)
        }
        if (-not $found) {
            return "FAIL $Name no visible window of class $WindowClass within 5 s"
        }
        # Gives the appear animation a second to finish before the capture.
        Start-Sleep -Milliseconds 1000

        $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $shot = [ToastdeckNative]::Capture($bounds.X, $bounds.Y, $bounds.Width, $bounds.Height)
        $themeSuffix = if ($Theme -eq 'system') { '' } else { "-$Theme" }
        $pngPath = Join-Path $env:TEMP "toastdeck-overlay-$Name$themeSuffix.png"
        $shot.Save($pngPath, [System.Drawing.Imaging.ImageFormat]::Png)

        $work = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
        $scale = [ToastdeckNative]::GetDpiForSystem() / 96.0
        $edge = [int][Math]::Round($MarginDips * $scale) + $Slack
        $width = $rect.Right - $rect.Left
        $height = $rect.Bottom - $rect.Top
        if ($width -le 0 -or $height -le 0) {
            return "FAIL $Name the window is empty ($width x $height)"
        }

        $problems = @()
        if ($Name -like '*left') {
            if ([Math]::Abs($rect.Left - $work.Left) -gt $edge) { $problems += "left edge $($rect.Left) is not near $($work.Left)" }
        }
        else {
            if ([Math]::Abs($work.Right - $rect.Right) -gt $edge) { $problems += "right edge $($rect.Right) is not near $($work.Right)" }
        }
        if ($Name -like 'top*') {
            if ([Math]::Abs($rect.Top - $work.Top) -gt $edge) { $problems += "top edge $($rect.Top) is not near $($work.Top)" }
        }
        else {
            if ([Math]::Abs($work.Bottom - $rect.Bottom) -gt $edge) { $problems += "bottom edge $($rect.Bottom) is not near $($work.Bottom)" }
        }
        if ($problems.Count -gt 0) {
            return "FAIL $Name window at $($rect.Left),$($rect.Top)-$($rect.Right),$($rect.Bottom): $($problems -join '; '); screenshot $pngPath"
        }
        return "PASS $Name $pngPath (window $($rect.Left),$($rect.Top)-$($rect.Right),$($rect.Bottom))"
    }
    catch {
        return "FAIL $Name $($_.Exception.Message)"
    }
    finally {
        if ($process) {
            try {
                # Close the window first: the process must exit cleanly by itself.
                if (-not $process.HasExited) {
                    [void][ToastdeckNative]::Close($WindowClass)
                    [void]$process.WaitForExit(5000)
                }
                if (-not $process.HasExited) {
                    Stop-Process -Id $process.Id -Force
                    [void]$process.WaitForExit(5000)
                    Write-Host "WARN $Name the process did not exit after WM_CLOSE and was stopped"
                }
            }
            catch {
                # The process may already have exited.
            }
            Start-Sleep -Milliseconds 500
        }
        if ($shot) { $shot.Dispose() }
    }
}

Push-Location $Repo
try {
    $buildLog = Join-Path ([System.IO.Path]::GetTempPath()) ("toastdeck-overlay-build-" + [guid]::NewGuid().ToString('N') + ".txt")
    # cargo writes progress to stderr; under 'Stop' Windows PowerShell 5 turns that into an error.
    $previousPreference = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    & cargo build --locked *> $buildLog
    $buildExit = $LASTEXITCODE
    $ErrorActionPreference = $previousPreference
    if ($buildExit -ne 0) {
        Get-Content -LiteralPath $buildLog | Select-Object -Last 30 | ForEach-Object { Write-Output $_ }
        Write-Output 'FAIL build cargo build --locked failed'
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

$names = if ($All) { @('top-left', 'top-right', 'bottom-left', 'bottom-right') } else { @($Corner) }
$failed = $false
$previousSettingsDir = $env:TOASTDECK_SETTINGS_DIR
$env:TOASTDECK_SETTINGS_DIR = $SettingsDir
try {
    # Only the theme is written; every other setting keeps its default.
    New-Item -ItemType Directory -Force -Path $SettingsDir | Out-Null
    Set-Content -LiteralPath (Join-Path $SettingsDir 'settings.txt') -Value "theme=$Theme" -Encoding ASCII
    foreach ($name in $names) {
        $line = Test-Corner $name $exe
        Write-Output $line
        if ($line.StartsWith('FAIL')) {
            $failed = $true
        }
    }
}
finally {
    # The variable belongs to the caller's session, so it gets its old value back.
    $env:TOASTDECK_SETTINGS_DIR = $previousSettingsDir
    Remove-Item -LiteralPath $SettingsDir -Recurse -Force -ErrorAction SilentlyContinue
}
if ($failed) { exit 1 }
exit 0
