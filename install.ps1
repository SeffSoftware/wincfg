#Requires -Version 5.1
<#
.SYNOPSIS
    Installs win-settings — a CLI for managing Windows settings.
.DESCRIPTION
    Downloads the latest win-settings.exe from GitHub Releases, copies it to
    $InstallDir, and adds that directory to the current user's PATH.
    No administrator rights required.
.PARAMETER InstallDir
    Where to place the binary. Defaults to %LOCALAPPDATA%\Programs\win-settings.
.EXAMPLE
    irm https://raw.githubusercontent.com/SeffSoftware/wincfg/main/install.ps1 | iex
.EXAMPLE
    .\install.ps1 -InstallDir "$HOME\.local\bin"
#>
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Programs\win-settings")
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$Repo        = "SeffSoftware/wincfg"
$BinaryName  = "win-settings.exe"
$ApiBase     = "https://api.github.com/repos/$Repo"

# ── helpers ──────────────────────────────────────────────────────────────────

function Write-Step   { param($m) Write-Host "  >> $m" -ForegroundColor Cyan    }
function Write-Ok     { param($m) Write-Host "  OK $m" -ForegroundColor Green   }
function Write-Warn   { param($m) Write-Host "  !! $m" -ForegroundColor Yellow  }
function Fail         { param($m) Write-Error $m; exit 1 }

# ── preflight ────────────────────────────────────────────────────────────────

if (-not $IsWindows -and $PSVersionTable.PSVersion.Major -ge 6) {
    Fail "win-settings only runs on Windows."
}

# ── fetch latest release ─────────────────────────────────────────────────────

Write-Step "Fetching latest release from github.com/$Repo ..."

try {
    $release = Invoke-RestMethod `
        -Uri     "$ApiBase/releases/latest" `
        -Headers @{ "User-Agent" = "win-settings-installer/1.0" }
} catch {
    Fail "Could not reach GitHub API: $_"
}

$version = $release.tag_name

# Pick the asset whose name contains the binary name
$asset = $release.assets | Where-Object { $_.name -like "*win-settings*x86_64*" -or $_.name -eq $BinaryName } | Select-Object -First 1

if (-not $asset) {
    Fail "No suitable asset found in release $version. Assets: $($release.assets.name -join ', ')"
}

$downloadUrl = $asset.browser_download_url
Write-Step "Found $($asset.name) ($version)"

# ── download ──────────────────────────────────────────────────────────────────

Write-Step "Downloading to $InstallDir ..."
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

$dest = Join-Path $InstallDir $BinaryName

try {
    Invoke-WebRequest -Uri $downloadUrl -OutFile $dest -UseBasicParsing
} catch {
    Fail "Download failed: $_"
}

Write-Ok "Saved to $dest"

# ── update PATH ───────────────────────────────────────────────────────────────

$userPath = [System.Environment]::GetEnvironmentVariable("PATH", "User")
if (-not $userPath) { $userPath = "" }

# Normalise for comparison (strip trailing slashes, case-insensitive)
$norm     = $InstallDir.TrimEnd('\', '/')
$existing = ($userPath -split ";") | ForEach-Object { $_.TrimEnd('\', '/') }

if ($existing -icontains $norm) {
    Write-Step "$InstallDir is already in PATH"
} else {
    $newPath = ($userPath.TrimEnd(';') + ";$InstallDir").TrimStart(';')
    [System.Environment]::SetEnvironmentVariable("PATH", $newPath, "User")
    Write-Ok "Added $InstallDir to your user PATH"
    Write-Warn "Restart your terminal (or open a new one) for the PATH change to take effect."
}

# ── done ─────────────────────────────────────────────────────────────────────

Write-Host ""
Write-Host "  win-settings $version installed successfully." -ForegroundColor Green
Write-Host "  Run: win-settings --help" -ForegroundColor White
Write-Host ""
