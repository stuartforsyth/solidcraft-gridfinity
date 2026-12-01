#!/usr/bin/env bash
# Cut a release into releases/<version>/, which is committed to git so that
# people can download the built plugin without an account, a release page or
# any build tools.
#
#   scripts/release.sh            build, gate, write releases/<version>/
#   scripts/release.sh --push     ... then commit and push it
#   scripts/release.sh --force    overwrite a version already in releases/
#
# The gate is the point of this script: it writes nothing until `plugin check`
# and every `plugin test` case pass against the real SolidCraft host. CI cannot
# do that — SolidCraft is not available on a runner — so a release is cut from
# a machine that has the app.
set -euo pipefail
cd "$(dirname "$0")/.."

push=0 force=0
for a in "$@"; do
  case "$a" in
    --push) push=1 ;;
    --force) force=1 ;;
    *) echo "unknown option: $a" >&2; exit 2 ;;
  esac
done

id=gridfinity
version=$(grep -m1 '^version' "$id-src/Cargo.toml" | cut -d'"' -f2)
manifest_version=$(python3 -c '
import json,sys; print(json.load(open(sys.argv[1]))["version"])' "$id/plugin.json")

[ "$version" = "$manifest_version" ] || {
  echo "version drift: Cargo.toml says $version, plugin.json says $manifest_version" >&2
  echo "  the manifest version is the one the host installs and reports - fix both" >&2
  exit 1
}

dir="releases/$version"
# Keyed on the zip, not the folder: writing the notes before cutting the
# release is the natural order, and the folder existing for that reason is not
# a published version.
if [ -f "$dir/$id-$version.zip" ] && [ "$force" = 0 ]; then
  echo "$dir/$id-$version.zip already exists - a published version is not rebuilt in place." >&2
  echo "  bump the version, or pass --force if it was never pushed." >&2
  exit 1
fi

# A release must be traceable to a commit, so the tree may not be dirty apart
# from what this script is about to write.
dirty=$(git status --porcelain | grep -v '^.. releases/' || true)
[ -z "$dirty" ] || { echo "working tree is dirty:" >&2; echo "$dirty" >&2; exit 1; }

cli=${SOLIDCRAFT_CLI:-$(command -v solidcraft-cli || true)}
[ -n "$cli" ] || { echo "solidcraft-cli not found; the host gate cannot be skipped" >&2; exit 1; }

echo "==> building $id $version"
./build.sh >/dev/null

echo "==> plugin check (what Install would refuse)"
"$cli" plugin check "dist/$id-$version.zip"

echo "==> plugin test --require-cases (every case, on the real host)"
# Against the FOLDER, not the zip: the zip ships no tests/, so testing it runs
# each entry's defaults only.
"$cli" plugin test "$id" --require-cases

echo "==> writing $dir"
mkdir -p "$dir"
cp "dist/$id-$version.zip" "$dir/"
( cd "$dir" && { command -v sha256sum >/dev/null \
    && sha256sum "$id-$version.zip" > SHA256SUMS \
    || shasum -a 256 "$id-$version.zip" > SHA256SUMS; } )
cat "$dir/SHA256SUMS"

if [ ! -f "$dir/RELEASE.md" ]; then
  cat > "$dir/RELEASE.md" <<NOTES
# $id $version

**[⬇ $id-$version.zip](https://github.com/stuartforsyth/solidcraft-gridfinity/raw/main/releases/$version/$id-$version.zip)**
· \`sha256 $(cut -d' ' -f1 "$dir/SHA256SUMS")\`

Released $(date +%F) by Stuart Forsyth, MIT.

TODO: what changed, what it needs, and what is still unproven. Keep the
"what is *not* checked" section honest - see releases/0.6.0/RELEASE.md.
NOTES
  echo "wrote a skeleton $dir/RELEASE.md - fill it in before pushing"
fi

grep -q "releases/$version/$id-$version.zip" releases/README.md || {
  echo >&2
  echo "releases/README.md does not link $version yet." >&2
  echo "  add it as the latest download and as a row in 'Every version', then re-run." >&2
  exit 1
}

echo
if [ "$push" = 1 ]; then
  git add "$dir" releases/README.md
  git commit -m "Release $version: the built plugin, downloadable from the repo"
  git push
  echo "pushed. The download link in releases/README.md is now live."
  echo "Tag it too, so the in-app update check can find it:"
  echo "  git tag -a v$version -m '$id $version' && git push origin v$version"
  echo "  gh release create v$version $dir/$id-$version.zip $dir/SHA256SUMS \\"
  echo "     --prerelease --notes-file $dir/RELEASE.md"
else
  echo "wrote $dir. Nothing has been committed."
  echo "  git add $dir releases/README.md && git commit && git push"
  echo "  (or re-run with --push)"
fi
