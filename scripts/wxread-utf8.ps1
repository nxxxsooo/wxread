# Windows PowerShell 5.1 decodes native stdout using Console.OutputEncoding.
$previousEncoding = [Console]::OutputEncoding
try {
    [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
    & (Join-Path $PSScriptRoot 'wxread.exe') @args | ForEach-Object { $_ }
} finally {
    [Console]::OutputEncoding = $previousEncoding
}
