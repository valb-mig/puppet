#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
out=$root/release
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

mkdir -p "$out" "$stage/puppet"
cp "$root/target/release/puppet" "$root/deploy/puppet.service" "$stage/puppet/"
tar -czf "$out/puppet-linux-x86_64.tar.gz" -C "$stage" puppet
cp "$root/deploy/install.sh" "$out/install.sh"

previous=$(git -C "$root" describe --tags --abbrev=0 2>/dev/null || true)
{
  echo '```sh'
  echo 'curl -fsSL https://github.com/valb-mig/puppet/releases/latest/download/install.sh | bash'
  echo '```'
  echo
  echo '## Mudanças'
  echo
  git -C "$root" log --no-merges --pretty='- %s' ${previous:+$previous..HEAD}
} > "$out/notes.md"
