#!/usr/bin/env bash
# Installs ZapFast Glass for the current user, beside the official ZapFast
# rather than over it: the binary as `zapfast-glass`, its icon, and a
# "ZapFast Glass" entry in the application launcher. It needs no root.
#
# Three ways to run it:
#   1. From a release archive:  ./install.sh
#   2. From a source checkout:  packaging/glass/install.sh
#      (builds with cargo first)
#   3. With nothing downloaded:
#      curl -fsSL https://raw.githubusercontent.com/PIWI10/zapfast-glass/glass/packaging/glass/install.sh | bash
#      (fetches the latest release build, x86_64 Linux only)
#
#   install.sh BINARY       install this already built executable instead
#   install.sh --uninstall  remove what this script installed; chats stay
#
# Environment:
#   PREFIX                 install prefix (default: ~/.local, with data in
#                          $XDG_DATA_HOME when it is set)
#   ZAPFAST_GLASS_VERSION  release tag to download (default: the latest)
set -euo pipefail

REPO=PIWI10/zapfast-glass
ASSET=zapfast-glass-x86_64-linux.tar.gz

fail() {
  echo "install.sh: $*" >&2
  exit 1
}

prefix=${PREFIX:-}
if [[ -n "$prefix" ]]; then
  # An explicit prefix owns everything, data included, and is made absolute
  # because a launcher cannot resolve a relative Exec path.
  mkdir -p "$prefix"
  prefix=$(cd -- "$prefix" && pwd)
  data_dir="$prefix/share"
else
  prefix="$HOME/.local"
  data_dir="${XDG_DATA_HOME:-$prefix/share}"
fi
installed="$prefix/bin/zapfast-glass"
entry="$data_dir/applications/zapfast-glass.desktop"
icon="$data_dir/icons/hicolor/scalable/apps/zapfast-glass.svg"

refresh_launcher() {
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$data_dir/applications" 2>/dev/null || true
  fi
}

if [[ "${1:-}" == "--uninstall" ]]; then
  rm -f -- "$installed" "$entry" "$icon"
  refresh_launcher
  echo "Removed ZapFast Glass. Your chats and settings were not touched."
  exit 0
fi

# Where this script lives; empty when it is piped into bash.
here=""
if [[ -n "${BASH_SOURCE[0]:-}" && -f "${BASH_SOURCE[0]}" ]]; then
  here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
fi

scratch=""
trap 'if [[ -n "$scratch" ]]; then rm -rf -- "$scratch"; fi' EXIT

if [[ -n "$here" && -f "$here/zapfast-glass.svg" ]]; then
  # A release archive: everything sits beside this script.
  binary=${1:-"$here/zapfast-glass"}
  entry_src="$here/zapfast-glass.desktop"
  icon_src="$here/zapfast-glass.svg"
elif [[ -n "$here" && -f "$here/../../Cargo.toml" ]]; then
  # A source checkout. cargo rebuilds only what changed, so an old build is
  # never installed by mistake.
  repo=$(cd -- "$here/../.." && pwd)
  entry_src="$here/zapfast-glass.desktop"
  icon_src="$repo/packaging/icons/zapfast.svg"
  if [[ -n "${1:-}" ]]; then
    binary=$1
  else
    binary="$repo/target/release/zapfast"
    if command -v cargo >/dev/null 2>&1; then
      echo "Building ZapFast Glass (several minutes the first time)…"
      (cd -- "$repo" && cargo build --release --locked)
    elif [[ ! -x "$binary" ]]; then
      fail "cargo is not installed and there is no build at $binary"
    fi
  fi
else
  # Nothing local: download the release build and install from it.
  [[ -z "${1:-}" ]] || fail "to install your own binary, run this script from a checkout or a release archive"
  [[ "$(uname -s)-$(uname -m)" == "Linux-x86_64" ]] ||
    fail "the release build is for x86_64 Linux only; build from source instead (see the README)"
  for tool in curl tar; do
    command -v "$tool" >/dev/null 2>&1 || fail "$tool is needed to download the release"
  done
  tag=${ZAPFAST_GLASS_VERSION:-}
  if [[ -n "$tag" ]]; then
    url="https://github.com/$REPO/releases/download/$tag/$ASSET"
  else
    url="https://github.com/$REPO/releases/latest/download/$ASSET"
  fi
  scratch=$(mktemp -d)
  echo "Downloading $url"
  # --retry-all-errors: a connection reset mid-download is retried too.
  curl -fL --retry 3 --retry-all-errors --proto '=https' --tlsv1.2 -o "$scratch/$ASSET" "$url"
  if command -v sha256sum >/dev/null 2>&1 &&
    curl -fsSL --retry 3 --retry-all-errors --proto '=https' --tlsv1.2 -o "$scratch/$ASSET.sha256" "$url.sha256"; then
    (cd -- "$scratch" && sha256sum --check --quiet "$ASSET.sha256") ||
      fail "the download does not match its checksum"
  fi
  tar -xzf "$scratch/$ASSET" -C "$scratch"
  binary="$scratch/zapfast-glass/zapfast-glass"
  entry_src="$scratch/zapfast-glass/zapfast-glass.desktop"
  icon_src="$scratch/zapfast-glass/zapfast-glass.svg"
fi

[[ -x "$binary" ]] || fail "no executable at $binary"

install -Dm755 "$binary" "$installed"
install -Dm644 "$icon_src" "$icon"
mkdir -p "$data_dir/applications"
# The entry names the binary by the full path just installed, quoted the way
# a Desktop Entry's Exec key wants, so it works whether or not ~/.local/bin is
# on the graphical session's PATH (the same rule as packaging/install-user.sh).
EXEC_PATH="$installed" awk '
  function quote(path,   out, i, c) {
    out = "\""
    for (i = 1; i <= length(path); i++) {
      c = substr(path, i, 1)
      if (c == "\"" || c == "`" || c == "$" || c == "\\") out = out "\\"
      if (c == "%") out = out "%"
      out = out c
    }
    return out "\""
  }
  /^Exec=/ {
    rest = $0
    sub(/^Exec=[^ ]*[ ]*/, "", rest)
    print "Exec=" quote(ENVIRON["EXEC_PATH"]) (rest != "" ? " " rest : "")
    next
  }
  { print }
' "$entry_src" > "$entry"
refresh_launcher

echo "Installed $installed"
echo "Installed $entry"
echo
echo "ZapFast Glass uses the same account, chats and settings as ZapFast."
echo "Never run the two at once: quit one (\`zapfast quit\`) before opening the other."
case ":$PATH:" in
  *":$prefix/bin:"*) ;;
  *) echo "Note: $prefix/bin is not on your PATH; the launcher entry works regardless." ;;
esac
