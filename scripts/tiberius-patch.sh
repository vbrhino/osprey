#!/usr/bin/env bash
# Shows or re-applies the vendored tiberius patch.
#   tiberius-patch.sh diff            patch of vendor/tiberius against pristine tiberius 0.13.0
#   tiberius-patch.sh apply <dir>     apply that patch to a (newer) tiberius source tree, report conflicts
# Pristine source: $TIBERIUS_PRISTINE, else the cargo registry copy of tiberius-0.13.0.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
vendor="$root/vendor/tiberius"

pristine="${TIBERIUS_PRISTINE:-}"
if [ -z "$pristine" ]; then
  for candidate in "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/tiberius-0.13.0; do
    [ -d "$candidate" ] && pristine="$candidate" && break
  done
fi
[ -n "$pristine" ] && [ -d "$pristine" ] || {
  echo "pristine tiberius-0.13.0 not found; run 'cargo fetch' or set TIBERIUS_PRISTINE" >&2
  exit 2
}

patch_text() {
  local tmp
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' RETURN
  ln -s "$pristine" "$tmp/a"
  ln -s "$vendor" "$tmp/b"
  (cd "$tmp" && diff -ruN --exclude=.cargo-ok --exclude=Cargo.lock a/ b/) || [ $? -eq 1 ]
}

case "${1:-}" in
  diff)
    patch_text
    ;;
  apply)
    target="${2:?usage: tiberius-patch.sh apply <dir>}"
    [ -d "$target" ] || { echo "not a directory: $target" >&2; exit 2; }
    patch_file="$(mktemp)"
    trap 'rm -f "$patch_file"' EXIT
    patch_text >"$patch_file"
    if patch -p1 --no-backup-if-mismatch -d "$target" <"$patch_file"; then
      echo "applied cleanly to $target"
    else
      echo "conflicts: see *.rej files under $target" >&2
      exit 1
    fi
    ;;
  *)
    echo "usage: $0 diff | apply <dir>" >&2
    exit 2
    ;;
esac
