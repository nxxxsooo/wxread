#!/bin/sh
# Clone a WeChat account's encrypted databases, then push them with rsync.
# Usage: push-snapshot.sh <account-dir> <host:dir | local-dir>
set -eu

[ $# -eq 2 ] || { echo "usage: $0 <account-dir> <host:dir | local-dir>" >&2; exit 2; }
account=${1%/}
dest=${2%/}
[ -d "$account/db_storage" ] || { echo "no db_storage in $account" >&2; exit 1; }

umask 077
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM

name=$(basename "$account")
mkdir "$tmp/$name"
# -c clones on APFS: near-instant, so WeChat has little time to write in between.
cp -Rc "$account/db_storage" "$tmp/$name/"
# --delete drops stale -wal/-shm files that no longer match their database.
rsync -a --delete "$tmp/$name" "$dest/"
