param([string]$OutDir = "dist")
$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$CliDir = Join-Path $RepoRoot "cli"
$GuiDir = Join-Path $RepoRoot "gui"

# Optional llvm-mingw fallback: used only when a clang for the gnullvm triple is found.
# Point $env:LLVM_MINGW_BIN at a custom install, otherwise PATH is searched.
$LlvmBin = if ($env:LLVM_MINGW_BIN) { $env:LLVM_MINGW_BIN } else {
    $found = Get-Command "x86_64-w64-mingw32-clang.exe" -ErrorAction SilentlyContinue
    if ($found) { Split-Path -Parent $found.Source } else { "" }
}
$LlvmClang = if ($LlvmBin) { Join-Path $LlvmBin "x86_64-w64-mingw32-clang.exe" } else { "" }
$LlvmStrip = if ($LlvmBin) { Join-Path $LlvmBin "llvm-strip.exe" } else { "" }
$TargetTriple = ""
if ($LlvmClang -and (Test-Path $LlvmClang)) {
    $env:PATH = "$LlvmBin;$(Join-Path $env:USERPROFILE '.cargo\bin');" + $env:PATH
    $env:CARGO_BUILD_TARGET = "x86_64-pc-windows-gnullvm"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = $LlvmClang
    $TargetTriple = "x86_64-pc-windows-gnullvm"
}

Push-Location $RepoRoot
try {
    python "scripts\pack_assets.py"
    if ($LASTEXITCODE -ne 0) { throw "Asset compression failed" }
} finally {
    Pop-Location
}

Push-Location $CliDir
try {
    cargo test
    if ($LASTEXITCODE -ne 0) { throw "Cargo tests failed" }
    cargo clippy --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "Cargo clippy failed" }
    cargo build --release --bin homeopathy --bin Homeopathy_GUI
    if ($LASTEXITCODE -ne 0) { throw "Cargo release build failed" }
} finally {
    Pop-Location
}

$ReleaseBinDir = if ($TargetTriple) { Join-Path $CliDir "target\$TargetTriple\release" } else { Join-Path $CliDir "target\release" }
$SuiteRoot = Join-Path $RepoRoot (Join-Path $OutDir "Homeopathy_Studio")
$StageDocs = Join-Path $SuiteRoot "docs"

New-Item -ItemType Directory -Force -Path $SuiteRoot, $StageDocs | Out-Null
$CliExe = Join-Path $SuiteRoot "homeopathy.exe"
$GuiExe = Join-Path $SuiteRoot "Homeopathy_GUI.exe"
Copy-Item -Force (Join-Path $ReleaseBinDir "homeopathy.exe") $CliExe
Copy-Item -Force (Join-Path $ReleaseBinDir "Homeopathy_GUI.exe") $GuiExe

if (Test-Path $LlvmStrip) {
    & $LlvmStrip --strip-all $CliExe $GuiExe
}

Copy-Item -Force (Join-Path $RepoRoot "docs\*.md") $StageDocs
foreach ($doc in @("README.md", "LICENSE", "DISCLAIMER.md", "PRIVACY.md", "SECURITY.md", "CHANGELOG.md")) {
    Copy-Item -Force (Join-Path $RepoRoot $doc) (Join-Path $SuiteRoot $doc)
}

# Generate SHA-256 checksums for staged release binaries
$hashes = @($CliExe, $GuiExe) | ForEach-Object {
    $h = (Get-FileHash -Algorithm SHA256 $_).Hash.ToLowerInvariant()
    "$h  $($_.Substring($SuiteRoot.Length + 1))"
}
Set-Content -Path (Join-Path $SuiteRoot "CHECKSUMS.txt") -Value ($hashes -join "`n") -Encoding UTF8
Write-Output "Staged compact Homeopathy Clinical Knowledge Studio in $SuiteRoot"
Get-Item $CliExe, $GuiExe | Select-Object Name, Length | Format-Table -AutoSize
