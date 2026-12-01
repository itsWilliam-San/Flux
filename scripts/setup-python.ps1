#requires -Version 5.1
$ErrorActionPreference = "Stop"

function Invoke-External
{
    param([Parameter(Mandatory = $true)][scriptblock]$Command)
    & $Command
    if ($LASTEXITCODE -ne 0)
    {
        throw "Comando externo falhou com exit code $LASTEXITCODE"
    }
}

Write-Host "==> Setting Standalone Python for Windows..."

$runtimeDir = "src-tauri/python-runtime"
if (Test-Path $runtimeDir)
{
    Remove-Item -Recurse -Force $runtimeDir
}
New-Item -ItemType Directory -Force -Path $runtimeDir | Out-Null

$archivePath = "python.tar.gz"
$downloadUrl = "https://github.com/astral-sh/python-build-standalone/releases/download/20261021/cpython-3.14.9+20261021-x86_64-pc-windows-msvc-install_only.tar.gz"

Write-Host "Downloading Python standalone..."
Invoke-WebRequest -Uri $downloadUrl -OutFile $archivePath

Write-Host "Extracting archive..."
Invoke-External { tar -xzf $archivePath -C $runtimeDir --strip-components=1 }
Remove-Item $archivePath

$pythonExe = Join-Path $runtimeDir "python.exe"
if (-not (Test-Path $pythonExe))
{
    throw "python.exe não encontrado em $runtimeDir após extração."
}

Write-Host "Upgrading pip and installing build tools..."
Invoke-External { & $pythonExe -m pip install --no-warn-script-location --upgrade pip setuptools wheel }

Write-Host "Installing PYTHON-SDK..."
Invoke-External { & $pythonExe -m pip install --no-warn-script-location -e ./sdk-python }

if (Test-Path "requirements.txt")
{
    Write-Host "Installing python dependencies..."
    Invoke-External { & $pythonExe -m pip install --no-warn-script-location -r requirements.txt }
} else
{
    Write-Warning "[WARN] requirements.txt not found. No dependencies installed"
}

Write-Host "==> Finished"
