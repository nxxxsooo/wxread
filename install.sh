#!/bin/sh
# Install the latest wxread release into ~/.local/bin (override with WXREAD_BIN).
set -eu

case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) target=aarch64-apple-darwin ;;
  Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
  Linux-aarch64) target=aarch64-unknown-linux-gnu ;;
  *) echo "No prebuilt wxread for $(uname -sm); build from source instead." >&2; exit 1 ;;
esac

bin=${WXREAD_BIN:-$HOME/.local/bin}
url=https://github.com/nxxxsooo/wxread/releases/latest/download
file=wxread-$target.tar.gz
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

curl -fsSL "$url/$file" -o "$tmp/$file"
curl -fsSL "$url/$file.sha256" -o "$tmp/$file.sha256"
cd "$tmp"
if command -v sha256sum >/dev/null; then
  sha256sum -c "$file.sha256" >/dev/null
else
  shasum -a 256 -c "$file.sha256" >/dev/null
fi
tar -xzf "$file"
mkdir -p "$bin"
install -m 755 wxread "$bin/wxread"
echo "Installed $("$bin/wxread" --version) to $bin/wxread"
