#!/usr/bin/env bash
# Installs the latest mssql-ui release for the current user (macOS, Linux, WSL). No sudo.
#
#   MSSQL_UI_REPO=owner/name ./install.sh
#
# MSSQL_UI_BASE_URL overrides the directory the archive and SHA256SUMS are fetched from (tests).
set -euo pipefail

die() {
  echo "install.sh: $*" >&2
  exit 1
}

[ -n "${MSSQL_UI_REPO:-}" ] || die "set MSSQL_UI_REPO=owner/name (the GitHub repository that publishes the releases)"
command -v curl >/dev/null 2>&1 || die "curl is required"

case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) target=aarch64-apple-darwin ;;
  Darwin-x86_64) target=x86_64-apple-darwin ;;
  Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
  *) die "unsupported platform $(uname -s) $(uname -m); build from source (see README.md)" ;;
esac

base="${MSSQL_UI_BASE_URL:-https://github.com/${MSSQL_UI_REPO}/releases/latest/download}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

echo "Fetching SHA256SUMS from ${base}"
curl -fsSL "${base}/SHA256SUMS" -o "${work}/SHA256SUMS" || die "cannot download ${base}/SHA256SUMS"

archive="$(awk -v t="$target" '{ n = $2; sub(/^\*/, "", n); if (n ~ ("^mssql-ui-.*-" t "\\.(tar\\.gz|zip)$")) { print n; exit } }' "${work}/SHA256SUMS")"
[ -n "$archive" ] || die "SHA256SUMS lists no archive for ${target}"

echo "Downloading ${archive}"
curl -fsSL "${base}/${archive}" -o "${work}/${archive}" || die "cannot download ${base}/${archive}"

expected="$(awk -v a="$archive" '{ n = $2; sub(/^\*/, "", n); if (n == a) { print $1; exit } }' "${work}/SHA256SUMS")"
if command -v sha256sum >/dev/null 2>&1; then
  actual="$(sha256sum "${work}/${archive}" | awk '{ print $1 }')"
elif command -v shasum >/dev/null 2>&1; then
  actual="$(shasum -a 256 "${work}/${archive}" | awk '{ print $1 }')"
else
  die "sha256sum or shasum is required to verify the download"
fi
[ "$expected" = "$actual" ] || die "checksum mismatch for ${archive}: expected ${expected}, got ${actual}"
echo "Checksum verified"

name="${archive%.tar.gz}"
name="${name%.zip}"

case "$target" in
  *-apple-darwin)
    command -v unzip >/dev/null 2>&1 || die "unzip is required"
    unzip -q "${work}/${archive}" -d "${work}/x"
    dest="${HOME}/Applications"
    mkdir -p "$dest"
    rm -rf "${dest}/mssql-ui.app"
    cp -R "${work}/x/${name}/mssql-ui.app" "${dest}/mssql-ui.app"
    xattr -dr com.apple.quarantine "${dest}/mssql-ui.app" 2>/dev/null || true
    echo "Removed the quarantine attribute from ${dest}/mssql-ui.app (the app is not notarized)"
    echo "Installed ${dest}/mssql-ui.app"
    ;;
  *)
    tar -xzf "${work}/${archive}" -C "$work"
    bin="${HOME}/.local/bin"
    apps="${HOME}/.local/share/applications"
    icons="${HOME}/.local/share/icons/hicolor/256x256/apps"
    mkdir -p "$bin" "$apps" "$icons"
    install -m 755 "${work}/${name}/mssql-ui" "${bin}/mssql-ui"
    install -m 644 "${work}/${name}/mssql-ui.png" "${icons}/mssql-ui.png"
    sed "s|^Exec=.*|Exec=${bin}/mssql-ui|" "${work}/${name}/mssql-ui.desktop" >"${apps}/mssql-ui.desktop"
    chmod 644 "${apps}/mssql-ui.desktop"
    echo "Installed ${bin}/mssql-ui and ${apps}/mssql-ui.desktop"
    case ":${PATH}:" in
      *":${bin}:"*) ;;
      *) echo "Note: ${bin} is not on PATH" ;;
    esac
    ;;
esac
