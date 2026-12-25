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
    Compress-Archive -LiteralPath @($exe, "$root/LICENSE", "$root/NOTICE.md") -DestinationPath $zip -Force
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
    $entries = (Get-ChildItem -LiteralPath $extract -Name | Sort-Object) -join ','
    if ($entries -cne 'LICENSE,NOTICE.md,wxread.exe') { throw "Unexpected ZIP entries: $entries" }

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
    Write-Host "Verified Windows ZIP, SHA-256 ($hash), --help, paths --json and status."
} finally {
    Remove-Item -LiteralPath $stage -Force -Recurse
}
