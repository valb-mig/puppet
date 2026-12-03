#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
port=${PUPPET_PORT:-7330}
bin=$HOME/.local/bin/puppet
unit=$HOME/.config/systemd/user/puppet.service

for tool in cargo pnpm node systemctl; do
  command -v "$tool" >/dev/null || { echo "puppet: falta $tool" >&2; exit 1; }
done

pnpm -C "$root/web" install --frozen-lockfile
pnpm -C "$root/web" build
cargo build --release --manifest-path "$root/Cargo.toml"

systemctl --user stop puppet.service 2>/dev/null || true
mkdir -p "$(dirname "$bin")" "$(dirname "$unit")"
install -m 755 "$root/target/release/puppet" "$bin"
sed -e "s#__BIN__#$bin#" -e "s#__PORT__#$port#" -e "s#__SHELL__#${SHELL:-/bin/bash}#" \
  "$root/deploy/puppet.service" > "$unit"

systemctl --user daemon-reload
systemctl --user enable --now puppet.service

if command -v tailscale >/dev/null; then
  tailscale serve --bg --https="$port" "http://127.0.0.1:$port" >/dev/null
  tailscale serve status | grep -o "https://[^ ]*:$port" | head -1 | sed 's/^/puppet: /'
else
  echo "puppet: http://127.0.0.1:$port"
fi
