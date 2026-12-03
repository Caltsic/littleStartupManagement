<#
.SYNOPSIS
    Idempotent script to download Microsoft Sysinternals Autoruns.zip and place
    target-triple suffixed autorunsc sidecars into src-tauri/binaries/.
#>
$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $PSScriptRoot
$BinDir = Join-Path $RepoRoot 'src-tauri\binaries'
New-Item -ItemType Directory -Force -Path $BinDir | Out-Null

$X64Target = Join-Path $BinDir 'autorunsc-x86_64-pc-windows-msvc.exe'
$Arm64Target = Join-Path $BinDir 'autorunsc-aarch64-pc-windows-msvc.exe'

$X64Ready = (Test-Path $X64Target) -and ((Get-Item $X64Target).Length -gt 0)
$Arm64Ready = (Test-Path $Arm64Target) -and ((Get-Item $Arm64Target).Length -gt 0)

if ($X64Ready -and $Arm64Ready) {
    Write-Host "[fetch-sidecar] Both sidecar binaries already exist."
    Get-Item $X64Target, $Arm64Target | ForEach-Object {
        Write-Host ("  - {0}: {1:N0} bytes" -f $_.Name, $_.Length)
    }
    exit 0
}

$ZipUrl = 'https://download.sysinternals.com/files/Autoruns.zip'
$ZipPath = Join-Path $env:TEMP ("Autoruns_" + [guid]::NewGuid().ToString("N") + ".zip")
$ExtractDir = Join-Path $env:TEMP ("Autoruns_Extract_" + [guid]::NewGuid().ToString("N"))

try {
    Write-Host "[fetch-sidecar] Downloading $ZipUrl ..."
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $ZipUrl -OutFile $ZipPath -UseBasicParsing

    Write-Host "[fetch-sidecar] Extracting archive..."
    Expand-Archive -Path $ZipPath -DestinationPath $ExtractDir -Force

    $AllFiles = Get-ChildItem -Path $ExtractDir -Recurse -File
    $Autorunsc64 = $AllFiles | Where-Object { $_.Name -ieq 'autorunsc64.exe' } | Select-Object -First 1
    $Autorunsc64a = $AllFiles | Where-Object { $_.Name -ieq 'autorunsc64a.exe' } | Select-Object -First 1

    if (-not $Autorunsc64) {
        throw "autorunsc64.exe was not found inside Autoruns.zip"
    }

    if (-not $X64Ready) {
        Copy-Item -Path $Autorunsc64.FullName -Destination $X64Target -Force
    }

    if (-not $Arm64Ready) {
        if ($Autorunsc64a) {
            Copy-Item -Path $Autorunsc64a.FullName -Destination $Arm64Target -Force
        } else {
            Write-Warning "[fetch-sidecar] autorunsc64a.exe not found in archive; falling back to autorunsc64.exe for aarch64 target."
            Copy-Item -Path $Autorunsc64.FullName -Destination $Arm64Target -Force
        }
    }

    Write-Host "[fetch-sidecar] Sidecar binaries ready:"
    Get-Item $X64Target, $Arm64Target | ForEach-Object {
        Write-Host ("  - {0}: {1:N0} bytes" -f $_.Name, $_.Length)
    }
}
finally {
    if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force -ErrorAction SilentlyContinue }
    if (Test-Path $ExtractDir) { Remove-Item $ExtractDir -Recurse -Force -ErrorAction SilentlyContinue }
}
