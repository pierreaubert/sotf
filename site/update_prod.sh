#!/bin/sh
# Push the static site to the production VPS.
#
# Release binaries are NOT uploaded: the VPS does not have room to mirror
# them. All download links on the site point to GitHub Releases
# (pierreaubert/sotf, sotf-systemwide, sotf-daw) or the platform stores.
# The server-side /downloads directory is left untouched (excluded from
# the --delete sync) until it is emptied manually.
#
# Run after `npm run build`.

set -eu

cd "$(dirname "$0")"

REMOTE_HOST="spin@vps-c2ea73ea.vps.ovh.net"
REMOTE_ROOT="/var/www/html/spinorama-sotf"

if [ ! -d dist ]; then
    echo "ERROR: site/dist/ missing — run 'npm run build' first" >&2
    exit 1
fi

echo "==> Uploading static site → ${REMOTE_HOST}:${REMOTE_ROOT}/"
rsync -avrz --delete \
    --exclude='/downloads' \
    dist/ "${REMOTE_HOST}:${REMOTE_ROOT}/"

echo "==> Done"
