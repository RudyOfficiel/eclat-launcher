# Éclat Launcher — vérification de l'environnement Windows
# Ce script ne modifie rien. Il affiche ce qui manque et la commande exacte.

$ErrorActionPreference = "Continue"

Write-Host ""
Write-Host "Éclat Launcher — vérification de l'environnement" -ForegroundColor Yellow
Write-Host "------------------------------------------------" -ForegroundColor DarkGray

$missing = @()

$node = Get-Command node -ErrorAction SilentlyContinue
if ($null -eq $node) {
    Write-Host "[ ] Node.js : absent" -ForegroundColor Red
    Write-Host "    winget install OpenJS.NodeJS.LTS" -ForegroundColor Gray
    $missing += "Node.js"
} else {
    Write-Host ("[x] Node.js : " + (node -v)) -ForegroundColor Green
}

$npm = Get-Command npm -ErrorAction SilentlyContinue
if ($null -eq $npm) {
    Write-Host "[ ] npm : absent (il vient avec Node.js)" -ForegroundColor Red
    $missing += "npm"
} else {
    Write-Host ("[x] npm : " + (npm -v)) -ForegroundColor Green
}

$rustc = Get-Command rustc -ErrorAction SilentlyContinue
if ($null -eq $rustc) {
    Write-Host "[ ] Rust : absent" -ForegroundColor Red
    Write-Host "    winget install Rustlang.Rustup" -ForegroundColor Gray
    Write-Host "    rustup default stable-msvc" -ForegroundColor Gray
    $missing += "Rust"
} else {
    Write-Host ("[x] Rust : " + (rustc -V)) -ForegroundColor Green
}

$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if ($null -eq $cargo) {
    Write-Host "[ ] Cargo : absent (il vient avec Rust)" -ForegroundColor Red
    $missing += "Cargo"
} else {
    Write-Host ("[x] Cargo : " + (cargo -V)) -ForegroundColor Green
}

$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (Test-Path $vswhere) {
    $vc = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($vc) {
        Write-Host "[x] Outils C++ Visual Studio : présents" -ForegroundColor Green
    } else {
        Write-Host "[ ] Outils C++ Visual Studio : absents" -ForegroundColor Red
        Write-Host "    winget install Microsoft.VisualStudio.2022.BuildTools --override `"--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended`"" -ForegroundColor Gray
        $missing += "Outils C++"
    }
} else {
    Write-Host "[ ] Visual Studio Build Tools : absents" -ForegroundColor Red
    Write-Host "    winget install Microsoft.VisualStudio.2022.BuildTools --override `"--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended`"" -ForegroundColor Gray
    $missing += "Visual Studio Build Tools"
}

# Identifiant officiel du client Edge WebView2.
$webviewGuid = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
$webviewPaths = @(
    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$webviewGuid",
    "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$webviewGuid",
    "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$webviewGuid"
)
$webviewFound = $false
foreach ($path in $webviewPaths) {
    $item = Get-ItemProperty -Path $path -ErrorAction SilentlyContinue
    if ($null -ne $item -and -not [string]::IsNullOrWhiteSpace($item.pv)) {
        $webviewFound = $true
        break
    }
}
if ($webviewFound) {
    Write-Host "[x] WebView2 : présent" -ForegroundColor Green
} else {
    Write-Host "[ ] WebView2 : introuvable. Installe le runtime : https://developer.microsoft.com/microsoft-edge/webview2/" -ForegroundColor Yellow
    $missing += "WebView2"
}

Write-Host ""
if ($missing.Count -eq 0) {
    Write-Host "Tout est prêt. Dans le dossier du projet :" -ForegroundColor Green
    Write-Host "  npm ci" -ForegroundColor White
    Write-Host "  npm run desktop:dev" -ForegroundColor White
} else {
    Write-Host ("À installer : " + ($missing -join ", ")) -ForegroundColor Yellow
    Write-Host "Après installation, fermez puis rouvrez PowerShell, et relancez ce script." -ForegroundColor Gray
}
Write-Host ""
