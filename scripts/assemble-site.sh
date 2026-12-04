#!/usr/bin/env bash
# Builds ./_site (static docs + cargo doc API) — same layout as GitHub Pages workflow.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "Generating Rust API documentation..."
cargo doc --no-deps -p isoflow-core -p isoflow-cli

rm -rf _site
mkdir -p _site

cp docs/index.html docs/examples.html docs/styles.css docs/logo.svg docs/favicon.svg \
  docs/validator-sandbox.js _site/
cp -r docs/badges _site/badges
[[ -f docs/favicon.ico ]] && cp docs/favicon.ico _site/

mkdir -p _site/api
cp -r target/doc/* _site/api/
cp docs/api-index-redirect.html _site/api/index.html
cp docs/serve.json _site/serve.json
cp docs/.nojekyll _site/.nojekyll

echo ""
echo "Site ready: ${ROOT}/_site"
echo "Run: ./scripts/serve-site.sh"
echo "API:  http://127.0.0.1:1430/api/"