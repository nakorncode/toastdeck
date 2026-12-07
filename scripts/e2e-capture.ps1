# End-to-end check of toast capture: starts toastdeck --dump-toasts, shows a
# toast with Windows PowerShell's WinRT API and waits for its push line.
# Output: PASS (exit 0), FAIL <reason> (exit 1), NEEDS-ACCESS <label> (exit 3).
# Windows PowerShell 5 compatible.

$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $buildLog = Join-Path ([System.IO.Path]::GetTempPath()) ("toastdeck-e2e-build-" + [guid]::NewGuid().ToString('N') + ".txt")
    & cargo build --locked *> $buildLog
    if ($LASTEXITCODE -ne 0) {
        Get-Content -LiteralPath $buildLog | Select-Object -Last 30 | ForEach-Object { Write-Output $_ }
        Write-Output 'FAIL cargo build --locked failed'
        exit 1
    }
    Remove-Item -LiteralPath $buildLog -ErrorAction SilentlyContinue

    $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
    $exe = Join-Path $targetDir 'debug\toastdeck.exe'
    if (-not (Test-Path -LiteralPath $exe)) {
        Write-Output "FAIL toastdeck.exe not found at $exe"
        exit 1
    }

    $outFile = Join-Path ([System.IO.Path]::GetTempPath()) ("toastdeck-e2e-" + [guid]::NewGuid().ToString('N') + ".txt")
    $proc = $null

    function Read-Lines {
        if (Test-Path -LiteralPath $outFile) {
            return @(Get-Content -LiteralPath $outFile -ErrorAction SilentlyContinue)
        }
        return @()
    }

    function Stop-Capture {
        if ($script:proc -and -not $script:proc.HasExited) {
            Stop-Process -Id $script:proc.Id -Force -ErrorAction SilentlyContinue
        }
    }

    try {
        $proc = Start-Process -FilePath $exe -ArgumentList ('--dump-toasts --out "' + $outFile + '"') -WindowStyle Hidden -PassThru

        # Wait up to 10 s for the access line.
        $accessLine = $null
        $deadline = (Get-Date).AddSeconds(10)
        while (-not $accessLine -and (Get-Date) -lt $deadline) {
            $accessLine = Read-Lines | Where-Object { $_ -like 'access *' } | Select-Object -First 1
            if (-not $accessLine) { Start-Sleep -Milliseconds 200 }
        }

        if (-not $accessLine) {
            Stop-Capture
            Write-Output 'NEEDS-ACCESS no access line within 10 s (a permission prompt may be waiting)'
            exit 3
        }
        Write-Output $accessLine
        $label = $accessLine.Substring('access '.Length)
        if ($label -ne 'capture on') {
            Stop-Capture
            Write-Output "NEEDS-ACCESS $label"
            exit 3
        }

        # Show a toast whose title carries a unique marker.
        $marker = 'toastdeck-e2e-' + [guid]::NewGuid().ToString('N')
        $xmlText = '<toast><visual><binding template="ToastGeneric"><text>' + $marker + '</text><text>e2e body</text></binding></visual></toast>'
        $appId = '{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe'
        try {
            [void][Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]
            [void][Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime]
            $xml = New-Object Windows.Data.Xml.Dom.XmlDocument
            $xml.LoadXml($xmlText)
            $toast = New-Object Windows.UI.Notifications.ToastNotification $xml
            [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($appId).Show($toast)
        } catch {
            Stop-Capture
            Write-Output ('FAIL could not show the toast: ' + $_.Exception.Message)
            exit 1
        }

        # Wait up to 15 s for the push line that carries the marker.
        $pushLine = $null
        $deadline = (Get-Date).AddSeconds(15)
        while (-not $pushLine -and (Get-Date) -lt $deadline) {
            $pushLine = Read-Lines | Where-Object { $_ -like 'push *' -and $_.Contains($marker) } | Select-Object -First 1
            if (-not $pushLine) { Start-Sleep -Milliseconds 300 }
        }

        Stop-Capture
        if ($pushLine) {
            Write-Output $pushLine
            Write-Output 'PASS'
            exit 0
        }
        Write-Output "FAIL no push line with $marker within 15 s"
        exit 1
    } finally {
        Stop-Capture
        Remove-Item -LiteralPath $outFile -ErrorAction SilentlyContinue
    }
} finally {
    Pop-Location
}
