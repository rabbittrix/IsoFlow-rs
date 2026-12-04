# Builds ./_site (static docs + cargo doc API) — same layout as GitHub Pages workflow.
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

Write-Host "Generating Rust API documentation..."
cargo doc --no-deps -p isoflow-core -p isoflow-cli

$Site = Join-Path $Root "_site"
if (Test-Path $Site) {
    Remove-Item -Recurse -Force $Site
}
New-Item -ItemType Directory -Path $Site | Out-Null

$Docs = Join-Path $Root "docs"
foreach ($file in @("index.html", "examples.html", "styles.css", "logo.svg", "favicon.svg", "validator-sandbox.js")) {
    Copy-Item (Join-Path $Docs $file) $Site
}
Copy-Item -Recurse (Join-Path $Docs "badges") (Join-Path $Site "badges")

if (Test-Path (Join-Path $Docs "favicon.ico")) {
    Copy-Item (Join-Path $Docs "favicon.ico") $Site
}

$ApiDst = Join-Path $Site "api"
New-Item -ItemType Directory -Path $ApiDst | Out-Null
Copy-Item -Recurse (Join-Path $Root "target\doc\*") $ApiDst
Copy-Item (Join-Path $Docs "api-index-redirect.html") (Join-Path $ApiDst "index.html") -Force
Copy-Item (Join-Path $Docs "serve.json") (Join-Path $Site "serve.json")
Copy-Item (Join-Path $Docs ".nojekyll") (Join-Path $Site ".nojekyll")

Write-Host ""
Write-Host "Site ready: $Site"
Write-Host "Run: .\scripts\serve-site.ps1"
Write-Host "API:  http://127.0.0.1:1430/api/"