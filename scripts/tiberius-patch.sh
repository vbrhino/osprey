#!/usr/bin/env bash
# Shows or re-applies the vendored tiberius patch.
#   tiberius-patch.sh diff            patch of vendor/tiberius against pristine tiberius 0.13.0
#   tiberius-patch.sh apply <dir>     apply that patch to a (newer) tiberius source tree; exit 1 on a conflict
#                                     or an already patched tree (never reverses)
#   tiberius-patch.sh check           apply onto a copy of pristine 0.13.0 and compare with vendor/tiberius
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

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

patch_text() {
  ln -sfn "$pristine" "$work/a"
  ln -sfn "$vendor" "$work/b"
  (cd "$work" && diff -ruN --exclude=.cargo-ok --exclude=Cargo.lock a/ b/) || [ $? -eq 1 ]
}

apply_patch() {
  patch_text >"$work/patch"
  if patch -p1 --forward --no-backup-if-mismatch -d "$1" <"$work/patch"; then
    echo "applied cleanly to $1"
  else
    echo "conflicts or already applied: see output and *.rej files under $1" >&2
    return 1
  fi
}

case "${1:-}" in
  diff)
    patch_text
    ;;
  apply)
    target="${2:?usage: tiberius-patch.sh apply <dir>}"
    [ -d "$target" ] || { echo "not a directory: $target" >&2; exit 2; }
    apply_patch "$target" || exit 1
    ;;
  check)
    cp -R "$pristine" "$work/copy"
    apply_patch "$work/copy" >/dev/null || exit 1
    diff -r --exclude=.cargo-ok --exclude=Cargo.lock "$work/copy" "$vendor" >/dev/null \
      || { echo "apply on pristine does not reproduce vendor/tiberius" >&2; exit 1; }
    echo "ok: apply on pristine reproduces vendor/tiberius"
    ;;
  *)
    echo "usage: $0 diff | apply <dir> | check" >&2
    exit 2
    ;;
esac
