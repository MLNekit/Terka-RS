# Repository hygiene check: no game assets, binaries, saves, C# code or non-English docs.
# Usage: pwsh -File scripts/check_repo_hygiene.ps1
$ErrorActionPreference = 'Stop'
$root = (git rev-parse --show-toplevel 2>$null)
if (-not $root) { $root = (Get-Location).Path }
Push-Location $root
try {
    $issues = @()
    $files = @(git ls-files)
    if ($files.Count -eq 0) {
        Write-Error "git ls-files returned no files; run from a git checkout."
    }

    $forbiddenExtensions = @(
        'png','jpg','jpeg','bmp','gif','webp','ico','tga','psd',
        'xnb','xwb','xsb','xgs','wav','mp3','ogg','flac',
        'exe','dll','pdb','lib','so','dylib',
        'cs','csproj','sln','fs','fsproj','vb','vbproj',
        'tmod','wld','plr','map'
    )
    $forbiddenPrefixes = @('.cache/', 'extracted/', 'target/', 'dist/', 'Content/')

    foreach ($file in $files) {
        $lower = $file.ToLowerInvariant().Replace('\', '/')
        $ext = [System.IO.Path]::GetExtension($lower).TrimStart('.')
        if ($forbiddenExtensions -contains $ext) {
            $issues += "Forbidden tracked file type: $file"
        }
        foreach ($prefix in $forbiddenPrefixes) {
            if ($lower.StartsWith($prefix)) {
                $issues += "Forbidden tracked directory: $file"
            }
        }
        if ($lower -match '(^|/)(terraria\.exe|steam_appid\.txt)$') {
            $issues += "Game installation file tracked: $file"
        }
    }

    $license = Join-Path $root 'LICENSE'
    if (-not (Test-Path $license)) {
        $issues += 'LICENSE file is missing'
    } else {
        $licenseText = Get-Content -Raw -Encoding UTF8 $license
        if ($licenseText -notmatch 'MIT License') {
            $issues += 'LICENSE does not contain the expected MIT License text'
        }
    }
    foreach ($required in @('README.md','CONTRIBUTING.md','SECURITY.md','THIRD_PARTY_NOTICES.md','TRADEMARK.md','docs/LEGAL.md','docs/legal/LEGAL_REVIEW.md','docs/LAUNCHER.md','docs/RELEASE.md')) {
        if (-not (Test-Path (Join-Path $root $required))) {
            $issues += "Required project file is missing: $required"
        }
    }

    $markdown = $files | Where-Object { $_.ToLowerInvariant().EndsWith('.md') }
    foreach ($file in $markdown) {
        $text = [System.IO.File]::ReadAllText((Join-Path $root $file), [System.Text.Encoding]::UTF8)
        if ($text -match '[\u0400-\u04FF]') {
            $issues += "Non-English (Cyrillic) text found in documentation: $file"
        }
    }

    if ($issues.Count -gt 0) {
        Write-Host "Repository hygiene check FAILED:" -ForegroundColor Red
        foreach ($issue in $issues) { Write-Host "  - $issue" -ForegroundColor Red }
        exit 1
    }
    Write-Host "Repository hygiene check passed: $($files.Count) tracked files, no game assets, binaries, saves or C# files."
    exit 0
} finally {
    Pop-Location
}
