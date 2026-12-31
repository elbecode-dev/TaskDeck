#!/usr/bin/env bash
#
# TaskDeck installer for x86_64 Linux: picks the file for this distribution from
# a GitHub release, checks its SHA-256 and hands it to the package manager.
#
# The layout of a system install belongs to install-linux.sh and the packages;
# this script only chooses among them. The one thing it installs itself is the
# per-user variant (--local), for systems without systemd or with a read-only
# /usr, where neither a package nor the core service is an option.

set -euo pipefail

readonly REPO=elbecode-dev/TaskDeck
readonly APP_ID=io.github.aufkrawall.Taskman
# Marks the desktop entry --local wrote, so --uninstall removes only that.
readonly LOCAL_MARKER='X-TaskDeck-Installer=local'
# Overridable so the detection can be exercised without the real system.
OS_RELEASE=${TASKDECK_OS_RELEASE:-/etc/os-release}

METHOD=
FROM=
VERSION=
UNINSTALL=0
ASSUME_YES=0
DRY_RUN=0
TMP=

usage() {
  cat <<'EOF'
TaskDeck installer.

Usage: bash install-taskdeck.sh [options]

Without options it detects the distribution, downloads the matching file of the
latest release, checks it and installs it.

Options:
  --local           install for you only, into ~/.local (no root, no service)
  --method <name>   arch, deb, rpm, tar or local instead of the detected one
  --version <v>     install this release instead of the latest
  --from <dir>      use release files already downloaded into <dir>
  --yes             do not ask before the package manager installs
  --dry-run         only say what would happen
  --uninstall       remove TaskDeck again (your settings stay)
  --help            show this help
EOF
}

say() { printf '[taskdeck] %s\n' "$*"; }
die() {
  printf '[taskdeck] error: %s\n' "$*" >&2
  exit 1
}

cleanup() {
  if [ -n "$TMP" ]; then
    rm -rf -- "$TMP"
  fi
}
trap cleanup EXIT

as_root() {
  if [ "$(id -u)" -eq 0 ]; then
    "$@"
  else
    command -v sudo >/dev/null 2>&1 || die "root is needed and sudo is missing; run this script as root"
    sudo "$@"
  fi
}

parse_args() {
  while [ "$#" -gt 0 ]; do
    case $1 in
      --local) METHOD=local ;;
      --method | --version | --from)
        [ "$#" -ge 2 ] || die "$1 needs a value"
        case $1 in
          --method) METHOD=$2 ;;
          --version) VERSION=${2#v} ;;
          --from) FROM=$2 ;;
        esac
        shift
        ;;
      --yes | -y) ASSUME_YES=1 ;;
      --dry-run) DRY_RUN=1 ;;
      --uninstall) UNINSTALL=1 ;;
      --help | -h)
        usage
        exit 0
        ;;
      *) die "unknown argument: $1 (see --help)" ;;
    esac
    shift
  done
  case $METHOD in
    '' | arch | deb | rpm | tar | local) ;;
    *) die "unknown method: $METHOD (arch, deb, rpm, tar or local)" ;;
  esac
}

os_field() {
  # os-release is shell syntax; read it in a subshell so nothing leaks here.
  if [ -r "$OS_RELEASE" ]; then
    # shellcheck disable=SC1090
    (. "$OS_RELEASE" && printf '%s' "${!1:-}")
  fi
}

# Which release file suits this system.
detect_method() {
  local ids
  ids=" $(os_field ID) $(os_field ID_LIKE) "
  # A read-only /usr, or no systemd to run the service: stay in the home folder.
  if [ -e "${TASKDECK_OSTREE_MARKER:-/run/ostree-booted}" ] || [[ $ids == *" steamos "* ]]; then
    echo local
  elif [ ! -d "${TASKDECK_SYSTEMD_DIR:-/run/systemd/system}" ]; then
    echo local
  elif [[ $ids == *" arch "* || $ids == *" cachyos "* || $ids == *" manjaro "* ]]; then
    echo arch
  elif [[ $ids == *" debian "* || $ids == *" ubuntu "* ]]; then
    echo deb
  elif [[ $ids == *" fedora "* || $ids == *" rhel "* || $ids == *" centos "* || $ids == *suse* ]]; then
    echo rpm
  else
    echo tar
  fi
}

check_platform() {
  local machine
  machine=$(uname -m)
  [ "$machine" = x86_64 ] || die "there are ready-made files for x86_64 only, this is $machine; build from source (see the README)"
  if ldd --version 2>&1 | grep -qi musl; then
    die "TaskDeck needs glibc, this system uses musl"
  fi
}

asset_suffix() {
  case $1 in
    arch) echo arch-x86_64.pkg.tar.zst ;;
    deb) echo debian-ubuntu-x86_64.deb ;;
    rpm) echo fedora-x86_64.rpm ;;
    tar | local) echo linux-x86_64.tar.gz ;;
  esac
}

fetch() {
  curl --fail --location --silent --show-error --proto '=https' --output "$2" "$1"
}

latest_version() {
  local url
  url=$(curl --fail --location --silent --show-error --proto '=https' --output /dev/null \
    --write-out '%{url_effective}' "https://github.com/$REPO/releases/latest")
  case $url in
    */releases/tag/v*) echo "${url##*/tag/v}" ;;
    *) die "cannot read the latest release from $url; pass --version" ;;
  esac
}

# Sets ASSET to the verified release file for method $1.
obtain() {
  local suffix name dir
  suffix=$(asset_suffix "$1")
  TMP=$(mktemp -d)
  # apt reads the package as its own user.
  chmod 755 "$TMP"
  if [ -n "$FROM" ]; then
    local -a found
    if [ -n "$VERSION" ]; then
      found=("$FROM/taskdeck-v$VERSION-$suffix")
    else
      found=("$FROM"/taskdeck-v*-"$suffix")
    fi
    [ "${#found[@]}" -eq 1 ] && [ -f "${found[0]}" ] || die "expected exactly one taskdeck-v*-$suffix in $FROM"
    name=${found[0]##*/}
    cp -- "${found[0]}" "${found[0]}.sha256" "$TMP/" || die "$name needs its .sha256 file beside it"
  else
    command -v curl >/dev/null 2>&1 || die "curl is missing"
    if [ -z "$VERSION" ]; then
      VERSION=$(latest_version)
    fi
    name=taskdeck-v$VERSION-$suffix
    dir=https://github.com/$REPO/releases/download/v$VERSION
    say "downloading $name"
    fetch "$dir/$name" "$TMP/$name"
    fetch "$dir/$name.sha256" "$TMP/$name.sha256"
  fi
  (cd "$TMP" && sha256sum --check --quiet "$name.sha256") || die "the checksum of $name does not match; nothing was installed"
  say "checksum of $name is correct"
  ASSET=$TMP/$name
}

local_paths() {
  [ -n "${HOME:-}" ] || die "HOME is not set"
  LOCAL_BIN=$HOME/.local/bin/taskdeck
  local data=${XDG_DATA_HOME:-$HOME/.local/share}
  LOCAL_DESKTOP=$data/applications/$APP_ID.desktop
  LOCAL_ICON=$data/icons/hicolor/scalable/apps/$APP_ID.svg
}

has_local_install() {
  local_paths
  [ -f "$LOCAL_DESKTOP" ] && grep -qxF "$LOCAL_MARKER" "$LOCAL_DESKTOP"
}

install_local() {
  local source=$1 exec_path
  local_paths
  if ! has_local_install; then
    local path
    for path in "$LOCAL_BIN" "${LOCAL_BIN%/*}/taskman"; do
      if [ -e "$path" ]; then
        die "$path exists and was not installed by this script; move it away first"
      fi
    done
  fi
  install -D -m 0755 -- "$source/bin/taskman" "$LOCAL_BIN"
  # Menu copies written by the program before the rename start `taskman`.
  ln -sfn -- taskdeck "${LOCAL_BIN%/*}/taskman"
  install -D -m 0644 -- "$source/$APP_ID.svg" "$LOCAL_ICON"
  # The menu must not depend on ~/.local/bin being in PATH. Exec is quoted as
  # the desktop entry specification asks; TryExec is a plain path.
  exec_path=${LOCAL_BIN//\\/\\\\}
  mkdir -p -- "${LOCAL_DESKTOP%/*}"
  while IFS= read -r line || [ -n "$line" ]; do
    case $line in
      Exec=*) printf 'Exec="%s"\n%s\n' "$exec_path" "$LOCAL_MARKER" ;;
      TryExec=*) printf 'TryExec=%s\n' "$exec_path" ;;
      Icon=*) printf 'Icon=%s\n' "$LOCAL_ICON" ;;
      *) printf '%s\n' "$line" ;;
    esac
  done <"$source/$APP_ID.desktop" >"$LOCAL_DESKTOP"
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q "${LOCAL_DESKTOP%/*}" || true
  fi
  say "installed for you: find TaskDeck in the application menu"
  say "without the core service, some details of other users' processes stay unavailable"
}

install_method() {
  local -a yes=()
  case $1 in
    arch)
      [ "$ASSUME_YES" -eq 1 ] && yes=(--noconfirm)
      if package_installed arch taskman; then
        say "taskdeck replaces the taskman package; your settings stay"
        # --noconfirm alone answers "no" to removing it; 4 is that question.
        [ "$ASSUME_YES" -eq 1 ] && yes+=(--ask 4)
      fi
      as_root pacman -U "${yes[@]}" "$ASSET"
      ;;
    deb)
      [ "$ASSUME_YES" -eq 1 ] && yes=(--yes)
      as_root apt-get install "${yes[@]}" "$ASSET"
      ;;
    rpm)
      if command -v dnf >/dev/null 2>&1; then
        [ "$ASSUME_YES" -eq 1 ] && yes=(--assumeyes)
        as_root dnf install "${yes[@]}" "$ASSET"
      elif command -v zypper >/dev/null 2>&1; then
        [ "$ASSUME_YES" -eq 1 ] && yes=(--non-interactive)
        as_root zypper "${yes[@]}" install --allow-unsigned-rpm "$ASSET"
      else
        die "neither dnf nor zypper found; try --method tar"
      fi
      ;;
    tar | local)
      mkdir "$TMP/payload"
      tar -xzf "$ASSET" -C "$TMP/payload"
      if [ "$1" = tar ]; then
        as_root bash "$TMP/payload/install-linux.sh"
      else
        install_local "$TMP/payload"
      fi
      ;;
  esac
}

package_installed() {
  case $1 in
    deb) [ "$(dpkg-query -W -f='${Status}' "$2" 2>/dev/null)" = "install ok installed" ] ;;
    rpm) command -v rpm >/dev/null 2>&1 && rpm -q "$2" >/dev/null 2>&1 ;;
    arch) command -v pacman >/dev/null 2>&1 && pacman -Q "$2" >/dev/null 2>&1 ;;
  esac
}

remove_package() {
  local -a yes=()
  case $1 in
    deb)
      [ "$ASSUME_YES" -eq 1 ] && yes=(--yes)
      as_root apt-get remove "${yes[@]}" "$2"
      ;;
    rpm)
      if command -v dnf >/dev/null 2>&1; then
        [ "$ASSUME_YES" -eq 1 ] && yes=(--assumeyes)
        as_root dnf remove "${yes[@]}" "$2"
      else
        [ "$ASSUME_YES" -eq 1 ] && yes=(--non-interactive)
        as_root zypper "${yes[@]}" remove "$2"
      fi
      ;;
    arch)
      [ "$ASSUME_YES" -eq 1 ] && yes=(--noconfirm)
      as_root pacman -R "${yes[@]}" "$2"
      ;;
  esac
}

uninstall() {
  local name kind
  if [ "$METHOD" != local ]; then
    for name in taskdeck taskman; do
      for kind in deb rpm arch; do
        if package_installed "$kind" "$name"; then
          remove_package "$kind" "$name"
          return
        fi
      done
    done
    for name in taskdeck taskman; do
      if [ -f "/usr/lib/$name/install-linux.sh" ]; then
        as_root bash "/usr/lib/$name/install-linux.sh" --uninstall
        return
      fi
    done
  fi
  has_local_install || die "no TaskDeck installation found"
  rm -f -- "$LOCAL_BIN" "${LOCAL_BIN%/*}/taskman" "$LOCAL_DESKTOP" "$LOCAL_ICON"
  say "removed; your settings in ~/.config/taskman stay"
}

main() {
  parse_args "$@"
  if [ "$UNINSTALL" -eq 1 ]; then
    uninstall
    return
  fi
  check_platform
  local method=${METHOD:-$(detect_method)}
  if [ "$method" = local ] && [ "$(id -u)" -eq 0 ]; then
    die "a --local install belongs to your own account: run the script without sudo"
  fi
  say "distribution: $(os_field PRETTY_NAME); method: $method"
  if [ "$DRY_RUN" -eq 1 ]; then
    say "would install the release file taskdeck-v${VERSION:-<latest>}-$(asset_suffix "$method")"
    return
  fi
  obtain "$method"
  install_method "$method"
}

main "$@"
