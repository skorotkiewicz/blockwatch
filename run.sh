#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")"
PORT="${PORT:-8000}"
printf 'ETERN is running at http://localhost:%s\n' "$PORT"
exec python -m http.server "$PORT"
