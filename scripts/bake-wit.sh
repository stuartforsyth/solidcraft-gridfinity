#!/usr/bin/env bash
# Pin gridfinity-src/wit/plugin.wit to the WIT of the SolidCraft build that is
# actually installed. A component built against any other WIT is refused at load
# ("built against craft:plugin@..."), and the copy on the solidcraft repo's
# default branch is normally ahead of the release.
#
#   scripts/bake-wit.sh                  detect the installed build, pin to it
#   scripts/bake-wit.sh <sha> [version]  pin to a commit you name
#
# Detection asks the MCP `version` tool over stdio: it is the only thing that
# reports the commit (`solidcraft-cli --version` gives the version alone, and
# there is no `exec version` — `version` is an MCP tool, not an engine command).
# Set SOLIDCRAFT_CLI to point at a particular solidcraft-cli.
set -euo pipefail
cd "$(dirname "$0")/.."

commit=${1:-}
version=${2:-unknown}

if [ -z "$commit" ]; then
  cli=${SOLIDCRAFT_CLI:-$(command -v solidcraft-cli || true)}
  [ -n "$cli" ] || { echo "solidcraft-cli not found; set SOLIDCRAFT_CLI or pass a commit" >&2; exit 2; }
  reply=$(printf '%s\n' \
    '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"bake-wit","version":"0"}}}' \
    '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
    '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"version","arguments":{}}}' \
    | "$cli" mcp --headless 2>/dev/null || true)
  read -r commit version < <(printf '%s' "$reply" | python3 -c '
import re, sys
# Anchor on the field names: the CLI wrapper also prints a 64-char AppImage
# cache hash, which a bare 40-hex match happily mistakes for a commit.
t = sys.stdin.read()
c = re.search(r"commit[^0-9a-f]{0,8}\b([0-9a-f]{40})\b", t)
v = re.search(r"version[^0-9]{0,8}([0-9]+\.[0-9]+\.[0-9]+)", t)
print(c.group(1) if c else "", v.group(1) if v else "unknown")
' || true)
  [ -n "$commit" ] || { echo "could not read the commit from '$cli mcp'; pass it: scripts/bake-wit.sh <sha>" >&2; exit 1; }
  echo "installed SolidCraft ${version:-unknown} at $commit"
fi

[[ $commit =~ ^[0-9a-f]{40}$ ]] || { echo "not a commit sha: $commit" >&2; exit 2; }

url="https://raw.githubusercontent.com/tangency-labs/solidcraft/$commit/crates/craft-plugin/wit/plugin.wit"
tmp=$(mktemp); trap 'rm -f "$tmp"' EXIT
curl -fsSL "$url" -o "$tmp"
head -1 "$tmp" | grep -q '^package craft:plugin@' \
  || { echo "fetched file is not the WIT: $url" >&2; exit 1; }

if cmp -s "$tmp" gridfinity-src/wit/plugin.wit; then
  echo "already pinned to $commit, nothing to do"
  exit 0
fi

cp "$tmp" gridfinity-src/wit/plugin.wit
sed -i -e "s|^  solidcraft version : .*|  solidcraft version : ${version:-unknown}|" \
       -e "s|^  commit             : .*|  commit             : $commit|" \
       -e "s|^  pinned on          : .*|  pinned on          : $(date +%F)|" \
       gridfinity-src/wit/PINNED
echo "pinned $(head -1 gridfinity-src/wit/plugin.wit) at $commit"
echo "now rebuild and re-run: solidcraft-cli plugin check gridfinity"
