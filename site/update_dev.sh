#!/bin/sh
# Push the static site to the dev server (web01.local).
#
# Release binaries are NOT uploaded: download links point to GitHub
# Releases, same as production. The server-side /downloads directory is
# left untouched (excluded from the --delete sync).
#
# Run after `npm run build`.

set -eu

cd "$(dirname "$0")"

REMOTE_HOST="web01.local"
REMOTE_ROOT="/var/www/html/sotf-dev"

if [ ! -d dist ]; then
    echo "ERROR: site/dist/ missing — run 'npm run build' first" >&2
    exit 1
fi

echo "==> Uploading static site → ${REMOTE_HOST}:${REMOTE_ROOT}/"
rsync -avrz --delete \
    --exclude='/downloads' \
    dist/ "${REMOTE_HOST}:${REMOTE_ROOT}/"

echo "==> Done"
