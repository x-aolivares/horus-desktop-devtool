#!/usr/bin/env bash
# ─────────────────────────────────────────────────────────────────────────────
# install.sh — Instalador unificado Horus (desktop + CLI/web).
#
# Modos:
#   --cli      (default) Instala Horus CLI/web como siempre (delega al instalador
#              de horus-devtool). Compatible con Git Bash / PowerShell bootstrap.
#   --desktop  Descarga e instala la app de escritorio (release prod-* más reciente).
#   --help     Muestra ayuda.
#
# Uso:
#   bash install.sh --cli
#   bash install.sh --desktop
#
# One-liner:
#   bash <(curl -fsSL --ssl-no-revoke https://raw.githubusercontent.com/x-aolivares/horus-desktop-devtool/master/install.sh) --cli
# ─────────────────────────────────────────────────────────────────────────────
set -euo pipefail

if [ -t 1 ]; then
  C_GREEN=$'\033[32m'; C_YELLOW=$'\033[33m'; C_RED=$'\033[31m'; C_CYAN=$'\033[36m'; C_RESET=$'\033[0m'
else
  C_GREEN=""; C_YELLOW=""; C_RED=""; C_CYAN=""; C_RESET=""
fi
info()    { printf '%s[horus]%s %s\n' "$C_CYAN" "$C_RESET" "$*"; }
success() { printf '%s[ok]%s    %s\n' "$C_GREEN" "$C_RESET" "$*"; }
warn()    { printf '%s[warn]%s  %s\n' "$C_YELLOW" "$C_RESET" "$*"; }
die()     { printf '%s[err]%s   %s\n' "$C_RED" "$C_RESET" "$*" >&2; exit 1; }

MODE="cli"
for arg in "$@"; do
  case "$arg" in
    --cli) MODE="cli" ;;
    --desktop) MODE="desktop" ;;
    --help|-h)
      sed -n '2,30p' "$0"
      exit 0
      ;;
    *) die "Argumento no reconocido: $arg (usa --cli | --desktop | --help)" ;;
  esac
done

OS="$(uname -s 2>/dev/null || echo unknown)"
case "$OS" in
  MINGW*|MSYS*|CYGWIN*) PLATFORM="windows" ;;
  Darwin*)              PLATFORM="mac" ;;
  Linux*)               PLATFORM="linux" ;;
  *)                    PLATFORM="linux" ;;
esac

ARCH="$(uname -m 2>/dev/null || echo x86_64)"
case "$ARCH" in
  x86_64|amd64) ARCH_NORM="x64" ;;
  arm64|aarch64) ARCH_NORM="arm64" ;;
  *) ARCH_NORM="x64" ;;
esac

install_cli() {
  info "Instalando Horus CLI/web (modo compatible, igual que antes)..."
  local url="${HORUS_CLI_INSTALL_URL:-https://raw.githubusercontent.com/x-aolivares/horus-backend-devtool/master/install.sh}"
  info "Delegando a: $url"
  bash <(curl -fsSL --ssl-no-revoke "$url")
}

latest_release_json() {
  curl -fsSL "https://api.github.com/repos/x-aolivares/horus-desktop-devtool/releases/latest"
}

pick_asset() {
  local json="$1"
  printf '%s' "$json" | $PYBIN -c "
import json,sys
platform=sys.argv[1]; arch=sys.argv[2]
data=json.load(sys.stdin)
assets=[a['browser_download_url'] for a in data.get('assets',[])]
def pick(*needles):
    for u in assets:
        name=u.rsplit('/',1)[-1].lower()
        if all(n in name for n in needles):
            return u
    return ''
url=''
if platform=='windows':
    url = pick('x64-setup','.exe') or pick('x64','en-us','.msi')
elif platform=='mac':
    if arch=='arm64':
        url = pick('aarch64','.dmg') or pick('aarch64','.app.tar.gz')
    else:
        url = pick('x64','.dmg') or pick('x64','.app.tar.gz')
else:
    url = pick('.appimage') or pick('amd64','.deb')
print(url)
" "$PLATFORM" "$ARCH_NORM"
}

pybin() {
  command -v python3 >/dev/null 2>&1 && { echo python3; return; }
  command -v python >/dev/null 2>&1 && { echo python; return; }
  command -v py >/dev/null 2>&1 && { echo "py -3"; return; }
  return 1
}

install_desktop() {
  info "Buscando última release desktop (prod-*)..."
  local json url name tmp PYBIN
  PYBIN="$(pybin)" || die "Se requiere Python para instalar desktop (o usa --cli)."
  json="$(latest_release_json)" || die "No se pudo consultar releases de GitHub."
  local tag
  tag="$(printf '%s' "$json" | $PYBIN -c 'import json,sys; print(json.load(sys.stdin).get("tag_name",""))')"
  [ -n "$tag" ] || die "No se encontró release publicada."
  info "Release: $tag"

  url="$(pick_asset "$json")"
  [ -n "$url" ] || die "No se encontró instalador para platform=$PLATFORM arch=$ARCH_NORM. Revisa: https://github.com/x-aolivares/horus-desktop-devtool/releases/latest"

  name="$(basename "$url")"
  tmp="${TMPDIR:-/tmp}/$name"
  info "Descargando: $name"
  curl -fL --progress-bar "$url" -o "$tmp"
  success "Descargado: $tmp"

  case "$PLATFORM" in
    windows)
      info "Abriendo instalador (Windows)..."
      if command -v cmd.exe >/dev/null 2>&1; then
        cmd.exe /c start "" "$(cygpath -w "$tmp" 2>/dev/null || echo "$tmp")" >/dev/null 2>&1 || true
      else
        powershell.exe -NoProfile -Command "Start-Process -FilePath '$tmp'" >/dev/null 2>&1 || true
      fi
      warn "Si SmartScreen bloquea: 'More info' -> 'Run anyway' (instalador no firmado)."
      ;;
    mac)
      info "Abriendo imagen/paquete (macOS)..."
      open "$tmp" || true
      warn "Si Gatekeeper bloquea: clic derecho -> Open (app no notarizada)."
      ;;
    linux)
      if [[ "$name" == *.AppImage ]]; then
        chmod +x "$tmp"
        mkdir -p "$HOME/.local/bin"
        cp "$tmp" "$HOME/.local/bin/horus-desktop.AppImage"
        success "Instalado en ~/.local/bin/horus-desktop.AppImage"
        info "Ejecuta: ~/.local/bin/horus-desktop.AppImage"
      elif [[ "$name" == *.deb ]]; then
        info "Instalando .deb (puede pedir sudo)..."
        sudo dpkg -i "$tmp" || sudo apt-get -f install -y
      else
        success "Paquete descargado: $tmp"
      fi
      ;;
  esac

  success "Listo."
}

case "$MODE" in
  cli) install_cli ;;
  desktop) install_desktop ;;
esac
