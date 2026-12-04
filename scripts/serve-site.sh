#!/usr/bin/env bash
# Serve ./_site on http://127.0.0.1:1430 (matches isoflow-ui tauri devUrl).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PORT="${PORT:-1430}"
cd "$ROOT"

if [[ "${1:-}" != "--skip-assemble" ]] || [[ ! -d _site ]]; then
  ./scripts/assemble-site.sh
fi

if command -v fuser >/dev/null 2>&1; then
  fuser -k "${PORT}/tcp" 2>/dev/null || true
elif command -v lsof >/dev/null 2>&1; then
  pid="$(lsof -ti tcp:"${PORT}" || true)"
  [[ -n "${pid}" ]] && kill "${pid}" 2>/dev/null || true
fi
sleep 0.4

echo ""
echo "Serving ${ROOT}/_site"
echo "Local:   http://127.0.0.1:${PORT}/"
echo "API:     http://127.0.0.1:${PORT}/api/"
echo ""

npx --yes serve _site -l "${PORT}" --no-port-switching