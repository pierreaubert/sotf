#!/bin/sh
# Push the static site + the release binaries to the dev server (web01.local).
#
# Two rsync passes:
#   1. site/dist/* (Astro build output) → /var/www/html/sotf-dev/
#   2. ../dist/<binaries>                → /var/www/html/sotf-dev/downloads/
#
# Run after `npm run build` (site).

set -eu

cd "$(dirname "$0")"

REMOTE_HOST="web01.local"
REMOTE_ROOT="/var/www/html/sotf-dev"
PROJECT_DIST="../dist"

# 1. Static site
if [ ! -d dist ]; then
    echo "ERROR: site/dist/ missing — run 'npm run build' first" >&2
    exit 1
fi

echo "==> Uploading static site → ${REMOTE_HOST}:${REMOTE_ROOT}/"
rsync -avrz --delete \
    --exclude='/downloads' \
    dist/ "${REMOTE_HOST}:${REMOTE_ROOT}/"

# 2. Release binaries
if [ ! -d "$PROJECT_DIST" ]; then
    echo "WARNING: $PROJECT_DIST not found — skipping binary upload" >&2
    exit 0
fi

echo "==> Uploading release binaries → ${REMOTE_HOST}:${REMOTE_ROOT}/downloads/"
rsync -avrz \
    --include='sotf-desktop-*' \
    --include='sotf-tui-*' \
    --include='sotf-systemwide-*' \
    --include='SHA256SUMS*' \
    --include='*.bundle' \
    --include='*.sig' \
    --include='*.cert' \
    --exclude='*' \
    "$PROJECT_DIST/" \
    "${REMOTE_HOST}:${REMOTE_ROOT}/downloads/"

echo "==> Done"
