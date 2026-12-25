param([Parameter(Mandatory)][string]$Binary)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$root = Split-Path $PSScriptRoot -Parent
$stage = Join-Path $env:RUNNER_TEMP ([Guid]::NewGuid().ToString())
$extract = Join-Path $stage extracted
$dist = New-Item -ItemType Directory -Force (Join-Path $root dist)
$name = 'wxread-x86_64-pc-windows-msvc.zip'
$zip = Join-Path $dist.FullName $name

try {
    New-Item -ItemType Directory $stage | Out-Null
    $exe = Join-Path $stage 'wxread.exe'
    Copy-Item -LiteralPath $Binary -Destination $exe
    $files = @($exe, "$root/LICENSE", "$root/NOTICE.md", "$root/scripts/wxread-utf8.ps1")
    Compress-Archive -LiteralPath $files -DestinationPath $zip -Force
    $hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    # Use LF so the sidecar also works with shasum -c and sha256sum -c.
    Set-Content -LiteralPath "$zip.sha256" -Value "$hash  $name`n" -Encoding ascii -NoNewline

    $line = Get-Content -LiteralPath "$zip.sha256" -Raw
    if (!$line.EndsWith("`n") -or $line.Contains("`r")) { throw 'Expected an LF checksum sidecar' }
    $checksum, $archiveName = $line.TrimEnd("`n") -split '  ', 2
    if ($archiveName -cne $name -or (Get-FileHash -LiteralPath (Join-Path $dist.FullName $archiveName)).Hash -ine $checksum) {
        throw "Checksum verification failed for $name"
    }

    Expand-Archive -LiteralPath $zip -DestinationPath $extract
    $entries = @(Get-ChildItem -LiteralPath $extract -Name)
    [Array]::Sort($entries, [StringComparer]::Ordinal)
    if (($entries -join ',') -cne 'LICENSE,NOTICE.md,wxread-utf8.ps1,wxread.exe') {
        throw "Unexpected ZIP entries: $entries"
    }

    $packagedExe = Join-Path $extract 'wxread.exe'
    # Smoke-test the extracted EXE with only Windows system DLLs on PATH.
    $oldPath = $env:PATH
    try {
        $env:PATH = "$env:SystemRoot\System32;$env:SystemRoot"
        $help = & $packagedExe --help | Out-String
        if (!$help.Contains('offline data')) { throw 'Expected Windows offline help' }
        $paths = & $packagedExe paths --json | ConvertFrom-Json
        if ($paths.platform -cne 'windows' -or ![IO.Path]::IsPathFullyQualified($paths.config_dir)) {
            throw 'Expected an absolute Windows config path'
        }
        $status = & $packagedExe status | Out-String
        if (!$status.Contains('offline only') -or !$status.Contains('Paths:')) { throw 'Expected offline status and paths' }
    } finally {
        $env:PATH = $oldPath
    }

    $legacyCheck = @'
$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSVersion -lt [Version]'5.1' -or $PSVersionTable.PSEdition -ne 'Desktop') {
    throw 'Expected Windows PowerShell 5.1'
}
[Console]::OutputEncoding = [Text.Encoding]::GetEncoding(437)
$env:APPDATA = Join-Path $PWD.Path '测试目录'
$expected = Join-Path $env:APPDATA 'wxread'
$paths = .\wxread-utf8.ps1 paths --json | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or $paths.config_dir -cne $expected) {
    throw "Expected config_dir '$expected', got '$($paths.config_dir)'"
}
if ([Console]::OutputEncoding.CodePage -ne 437) {
    throw 'The helper did not restore the legacy console code page'
}
Write-Output 'Windows PowerShell 5.1: exact Chinese config path and restored code page 437 verified.'
'@
    $legacyShell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    $encodedCheck = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($legacyCheck))
    Push-Location -LiteralPath $extract
    try {
        & $legacyShell -NoLogo -NoProfile -NonInteractive -EncodedCommand $encodedCheck
    } finally {
        Pop-Location
    }
    Write-Host "Verified Windows ZIP, SHA-256 ($hash), --help, paths --json, status and legacy PowerShell UTF-8."
} finally {
    Remove-Item -LiteralPath $stage -Force -Recurse
}
