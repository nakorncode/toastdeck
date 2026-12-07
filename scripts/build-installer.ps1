# Builds the toastdeck setup file with NSIS and prints its path as the last line.
#
#   powershell -ExecutionPolicy Bypass -File scripts/build-installer.ps1
#
# -TestInstall builds the variant that only copies files into its target folder (see
# scripts/e2e-installer.ps1). -SkipBuild uses the release executable that is already there.
[CmdletBinding()]
param(
    [string]$OutDir,
    [switch]$SkipBuild,
    [switch]$TestInstall,
    [ValidateRange(0, 4)]
    [int]$NsisVerbosity = 2
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot

function Find-MakeNsis {
    $onPath = Get-Command makensis -ErrorAction SilentlyContinue
    if ($onPath) { return $onPath.Source }
    foreach ($root in ${env:ProgramFiles(x86)}, $env:ProgramFiles) {
        if (-not $root) { continue }
        $candidate = Join-Path $root 'NSIS\makensis.exe'
        if (Test-Path $candidate) { return $candidate }
    }
    throw 'makensis was not found; install NSIS 3 or put makensis on PATH'
}

$makensis = Find-MakeNsis

Push-Location $repo
try {
    $metadata = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
    $version = ($metadata.packages | Where-Object { $_.name -eq 'toastdeck' }).version
    if ($version -notmatch '^\d+\.\d+\.\d+$') {
        throw "the crate version '$version' is not of the form x.y.z"
    }

    if (-not $SkipBuild) {
        cargo build --release --locked
        if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
    }
    $exe = Join-Path $metadata.target_directory 'release\toastdeck.exe'
    if (-not (Test-Path $exe)) { throw "no release executable at $exe" }

    if (-not $OutDir) { $OutDir = Join-Path $metadata.target_directory 'installer' }
    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
    $out = Join-Path (Resolve-Path $OutDir).Path "toastdeck-setup-$version.exe"

    $nsisArgs = @(
        "/V$NsisVerbosity",
        '/WX',
        "/DVERSION=$version",
        "/DREPO=$repo",
        "/DEXE_SOURCE=$exe",
        "/DOUTFILE=$out"
    )
    if ($TestInstall) { $nsisArgs += '/DTEST_INSTALL' }
    $nsisArgs += (Join-Path $repo 'installer\toastdeck.nsi')

    & $makensis @nsisArgs
    if ($LASTEXITCODE -ne 0) { throw "makensis failed with exit code $LASTEXITCODE" }
    Write-Output $out
} finally {
    Pop-Location
}
