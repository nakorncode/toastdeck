$ErrorActionPreference = 'Stop'

# Run from the repository root (the parent of this scripts folder).
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root

$failed = $false

function Report-Ok([string]$name) {
    Write-Output "ok $name"
}

function Report-Fail([string]$name, [string]$detail) {
    Write-Output "FAIL ${name}: $detail"
    $script:failed = $true
}

# (1) Build the debug binary with the locked dependency set.
& cargo build --locked
if ($LASTEXITCODE -ne 0) {
    Report-Fail 'build' "cargo build --locked exited with $LASTEXITCODE"
    exit 1
}
Report-Ok 'build'

# (2) Locate the executable.
if ([string]::IsNullOrEmpty($env:CARGO_TARGET_DIR)) {
    $targetDir = Join-Path $root 'target'
} else {
    $targetDir = $env:CARGO_TARGET_DIR
}
$exe = Join-Path (Join-Path $targetDir 'debug') 'toastdeck.exe'
if (-not (Test-Path -LiteralPath $exe)) {
    Report-Fail 'exe' "not found at $exe"
    exit 1
}
Report-Ok 'exe'

# (3) Version information.
$info = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($exe)

if ($info.ProductName -ceq 'ToastDeck') {
    Report-Ok 'product-name'
} else {
    Report-Fail 'product-name' "expected 'ToastDeck', got '$($info.ProductName)'"
}

if ($info.FileDescription -and $info.FileDescription.StartsWith('ToastDeck')) {
    Report-Ok 'file-description'
} else {
    Report-Fail 'file-description' "expected prefix 'ToastDeck', got '$($info.FileDescription)'"
}

$manifest = Get-Content -LiteralPath (Join-Path $root 'Cargo.toml') -Raw
$version = [regex]::Match($manifest, '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
if ($version -and $info.FileVersion -and $info.FileVersion.StartsWith($version)) {
    Report-Ok 'file-version'
} else {
    Report-Fail 'file-version' "expected prefix '$version', got '$($info.FileVersion)'"
}

# (4) Embedded icon: sample the pixel at the centre column, 78% down the height.
try {
    Add-Type -AssemblyName System.Drawing
    $icon = [System.Drawing.Icon]::ExtractAssociatedIcon($exe)
    if ($null -eq $icon) {
        Report-Fail 'icon-pixel' 'ExtractAssociatedIcon returned null'
    } else {
        $bitmap = $icon.ToBitmap()
        $x = [int][math]::Floor($bitmap.Width / 2)
        $y = [int][math]::Floor(0.78 * $bitmap.Height)
        $pixel = $bitmap.GetPixel($x, $y)
        $targets = @(0x63, 0x66, 0xF1)
        $actual = @($pixel.R, $pixel.G, $pixel.B)
        $bad = @()
        for ($i = 0; $i -lt 3; $i++) {
            if ([math]::Abs([int]$actual[$i] - [int]$targets[$i]) -gt 48) {
                $bad += $i
            }
        }
        $hex = '#{0:X2}{1:X2}{2:X2}' -f $pixel.R, $pixel.G, $pixel.B
        if ($bad.Count -eq 0) {
            Report-Ok "icon-pixel ($hex at $x,$y)"
        } else {
            Report-Fail 'icon-pixel' "pixel $hex at $x,$y is not within 48 of #6366F1"
        }
        $bitmap.Dispose()
        $icon.Dispose()
    }
} catch {
    Report-Fail 'icon-pixel' $_.Exception.Message
}

# (5) Application manifest: the executable must contain the PerMonitorV2 setting.
$bytes = [System.IO.File]::ReadAllBytes($exe)
$text = [System.Text.Encoding]::GetEncoding('iso-8859-1').GetString($bytes)
if ($text.Contains('PerMonitorV2')) {
    Report-Ok 'manifest-per-monitor-v2'
} else {
    Report-Fail 'manifest-per-monitor-v2' 'PerMonitorV2 not found in the executable'
}

if ($failed) {
    exit 1
}
exit 0
