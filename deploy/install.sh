#!/usr/bin/env bash
set -euo pipefail

repo=valb-mig/puppet
port=${PUPPET_PORT:-7330}
bin=$HOME/.local/bin/puppet
unit=$HOME/.config/systemd/user/puppet.service
here=$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

need() {
  for tool in "$@"; do
    command -v "$tool" >/dev/null || { echo "puppet: falta $tool" >&2; exit 1; }
  done
}

need node systemctl

if [ -f "$here/puppet.service" ] && [ -f "$here/../Cargo.toml" ]; then
  root=$(cd "$here/.." && pwd)
  need cargo pnpm
  pnpm -C "$root/web" install --frozen-lockfile
  pnpm -C "$root/web" build
  cargo build --release --manifest-path "$root/Cargo.toml"
  cp "$root/target/release/puppet" "$root/deploy/puppet.service" "$work/"
else
  need curl tar
  [ "$(uname -m)" = x86_64 ] || { echo "puppet: a release é só para x86_64; instale pelo código" >&2; exit 1; }
  curl -fsSL "https://github.com/$repo/releases/latest/download/puppet-linux-x86_64.tar.gz" | tar -xz -C "$work" --strip-components=1
fi

systemctl --user stop puppet.service 2>/dev/null || true
mkdir -p "$(dirname "$bin")" "$(dirname "$unit")"
install -m 755 "$work/puppet" "$bin"
sed -e "s#__BIN__#$bin#" -e "s#__PORT__#$port#" -e "s#__SHELL__#${SHELL:-/bin/bash}#" \
  "$work/puppet.service" > "$unit"

systemctl --user daemon-reload
systemctl --user enable --now puppet.service

if command -v tailscale >/dev/null; then
  tailscale serve --bg --https="$port" "http://127.0.0.1:$port" >/dev/null
  tailscale serve status | grep -o "https://[^ ]*:$port" | head -1 | sed 's/^/puppet: /'
else
  echo "puppet: http://127.0.0.1:$port"
fi
