#!/usr/bin/env bash
set -euo pipefail

# Run from ui/ so Trunk finds index.html wherever the script is called from.
cd "$(dirname "$0")"
exec trunk serve --port 8080 "$@"

