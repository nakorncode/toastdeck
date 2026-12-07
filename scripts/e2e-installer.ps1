# Checks the installer without installing toastdeck on this machine.
#
#   powershell -ExecutionPolicy Bypass -File scripts/e2e-installer.ps1
#
# 1. Builds the real setup file (never run here).
# 2. Builds the TEST_INSTALL variant and refuses to run it unless its compile log holds none of the
#    instructions that reach outside the target folder.
# 3. Installs the variant into a new temporary folder, checks the files, uninstalls it and checks
#    that the folder is gone and that the machine's toastdeck entries did not change.
[CmdletBinding()]
param([switch]$SkipBuild)

$ErrorActionPreference = 'Stop'
$build = Join-Path $PSScriptRoot 'build-installer.ps1'
$work = Join-Path ([IO.Path]::GetTempPath()) "toastdeck-installer-check-$PID"
$installDir = Join-Path $work 'installed'

$shipped = @(
    'toastdeck.exe',
    'LICENSE',
    'uninstall.exe',
    'sounds\wav\NOTICE.md',
    'sounds\aosp\NOTICE.md',
    'sounds\aosp\LICENSE-APACHE-2.0.txt'
)

# Compile-log lines of instructions that change something outside the target folder: the first
# group always does, the second does unless its path starts with $INSTDIR.
$outside = '^\s*(WriteReg\w*|DeleteReg\w*|CreateShortCut|Exec\w*|SendMessage|FindWindow|' +
    'WriteINIStr|DeleteINI\w*|CopyFiles|Rename|Plugin command)\b'
$astray = '^\s*(Delete|RMDir|CreateDirectory|SetOutPath|WriteUninstaller):\s(?!"\$INSTDIR[\\"])'

function Get-MachineState {
    $paths = @{
        Uninstall = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\toastdeck'
        Run       = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    }
    $shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'toastdeck.lnk'
    $entry = ''
    if (Test-Path $paths.Uninstall) {
        $entry = (Get-ItemProperty $paths.Uninstall | Out-String)
    }
    $run = (Get-ItemProperty $paths.Run -Name toastdeck -ErrorAction SilentlyContinue).toastdeck
    $link = ''
    if (Test-Path $shortcut) { $link = (Get-Item $shortcut).LastWriteTimeUtc.Ticks }
    return "uninstall=[$entry] run=[$run] shortcut=[$link]"
}

function Invoke-Setup([string]$Path, [string]$Arguments) {
    $process = Start-Process -FilePath $Path -ArgumentList $Arguments -PassThru -Wait
    if ($process.ExitCode -ne 0) { throw "$Path exited with $($process.ExitCode)" }
}

New-Item -ItemType Directory -Path $work | Out-Null
try {
    $realDir = Join-Path $work 'real'
    $realLog = @(& $build -OutDir $realDir -SkipBuild:$SkipBuild -NsisVerbosity 4)
    $real = $realLog[-1]
    if (-not (Test-Path $real)) { throw 'the setup file was not written' }
    # Positive control: the pattern must see these instructions in the real build.
    if (-not ($realLog -match $outside) -or -not ($realLog -match $astray)) {
        throw 'the compile-log check matches nothing'
    }

    $testDir = Join-Path $work 'test'
    $testLog = @(& $build -OutDir $testDir -SkipBuild -TestInstall -NsisVerbosity 4)
    $test = $testLog[-1]
    $reaching = @($testLog -match $outside) + @($testLog -match $astray)
    if ($reaching.Count -gt 0) {
        throw "the test variant reaches outside its folder: $($reaching -join '; ')"
    }

    $before = Get-MachineState

    # /D= must be the last argument and is not quoted.
    Invoke-Setup $test "/S /D=$installDir"
    foreach ($file in $shipped) {
        if (-not (Test-Path (Join-Path $installDir $file))) { throw "missing after install: $file" }
    }
    $extra = @(Get-ChildItem $installDir -Recurse -File).Count - $shipped.Count
    if ($extra -ne 0) { throw "unexpected files after install: $extra" }

    # A clean Windows has no Visual C++ runtime, and the setup file ships none.
    $bytes = [IO.File]::ReadAllBytes((Join-Path $installDir 'toastdeck.exe'))
    if ([Text.Encoding]::ASCII.GetString($bytes) -match 'VCRUNTIME\d+\w*\.dll') {
        throw "the program needs $($Matches[0]), which setup does not ship"
    }

    # A program file that stays in use must stop setup and uninstall before they change anything.
    # The open handle refuses writing and deleting, as a running program does.
    $locked = Join-Path $work 'uninstall-locked.exe'
    Copy-Item (Join-Path $installDir 'uninstall.exe') $locked
    $handle = [IO.File]::Open((Join-Path $installDir 'toastdeck.exe'), 'Open', 'Read', 'Read')
    try {
        foreach ($run in @(@($test, "/S /D=$installDir"), @($locked, "/S _?=$installDir"))) {
            $process = Start-Process -FilePath $run[0] -ArgumentList $run[1] -PassThru -Wait
            if ($process.ExitCode -eq 0) { throw "$($run[0]) succeeded with the program in use" }
        }
        foreach ($file in $shipped) {
            if (-not (Test-Path (Join-Path $installDir $file))) {
                throw "removed while the program was in use: $file"
            }
        }
    } finally {
        $handle.Dispose()
    }

    # A copy of the uninstaller with _?= waits until done and can remove the installed one.
    $uninstaller = Join-Path $work 'uninstall-copy.exe'
    Copy-Item (Join-Path $installDir 'uninstall.exe') $uninstaller
    Invoke-Setup $uninstaller "/S _?=$installDir"
    if (Test-Path $installDir) {
        $left = (Get-ChildItem $installDir -Recurse -Force | ForEach-Object FullName) -join ', '
        throw "the folder remains after uninstall: $left"
    }

    $after = Get-MachineState
    if ($before -ne $after) { throw "the machine changed: before $before after $after" }

    $size = [math]::Round((Get-Item $real).Length / 1KB)
    Write-Output "PASS installer: $($shipped.Count) files installed and removed; setup file $size KB"
} finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
