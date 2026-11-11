# Installs the latest mssql-ui release for the current user (Windows x86_64). No admin rights.
#
#   $env:MSSQL_UI_REPO = "owner/name"; .\install.ps1
#
# MSSQL_UI_BASE_URL overrides the directory the archive and SHA256SUMS are fetched from (tests).
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

if (-not $env:MSSQL_UI_REPO) {
    throw "set `$env:MSSQL_UI_REPO = 'owner/name' (the GitHub repository that publishes the releases)"
}
if (-not [Environment]::Is64BitOperatingSystem -or $env:PROCESSOR_ARCHITECTURE -eq "ARM64") {
    throw "unsupported platform: only Windows x86_64 has a release; build from source (see README.md)"
}

$target = "x86_64-pc-windows-msvc"
$base = if ($env:MSSQL_UI_BASE_URL) { $env:MSSQL_UI_BASE_URL } else { "https://github.com/$($env:MSSQL_UI_REPO)/releases/latest/download" }
$work = Join-Path ([IO.Path]::GetTempPath()) ("mssql-ui-" + [Guid]::NewGuid())
New-Item -ItemType Directory -Path $work | Out-Null

try {
    Write-Host "Fetching SHA256SUMS from $base"
    $sums = Join-Path $work "SHA256SUMS"
    Invoke-WebRequest -UseBasicParsing -Uri "$base/SHA256SUMS" -OutFile $sums

    $entry = Get-Content $sums |
        ForEach-Object { $f = $_ -split "\s+", 2; [pscustomobject]@{ Hash = $f[0]; Name = $f[1].TrimStart("*").Trim() } } |
        Where-Object { $_.Name -like "mssql-ui-*-$target.zip" } |
        Select-Object -First 1
    if (-not $entry) { throw "SHA256SUMS lists no archive for $target" }

    Write-Host "Downloading $($entry.Name)"
    $zip = Join-Path $work $entry.Name
    Invoke-WebRequest -UseBasicParsing -Uri "$base/$($entry.Name)" -OutFile $zip

    $actual = (Get-FileHash -Algorithm SHA256 -Path $zip).Hash
    if ($actual -ne $entry.Hash.ToUpperInvariant() -and $actual -ne $entry.Hash) {
        throw "checksum mismatch for $($entry.Name): expected $($entry.Hash), got $actual"
    }
    Write-Host "Checksum verified"

    Expand-Archive -Path $zip -DestinationPath (Join-Path $work "x")
    $exe = Get-ChildItem -Path (Join-Path $work "x") -Recurse -Filter "mssql-ui.exe" | Select-Object -First 1
    if (-not $exe) { throw "the archive holds no mssql-ui.exe" }

    $dest = Join-Path $env:LOCALAPPDATA "Programs\mssql-ui"
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    Copy-Item -Force $exe.FullName (Join-Path $dest "mssql-ui.exe")

    $menu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
    $shell = New-Object -ComObject WScript.Shell
    $link = $shell.CreateShortcut((Join-Path $menu "mssql-ui.lnk"))
    $link.TargetPath = Join-Path $dest "mssql-ui.exe"
    $link.WorkingDirectory = $dest
    $link.Save()

    Write-Host "Installed $dest\mssql-ui.exe and a Start-menu shortcut"
}
finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
