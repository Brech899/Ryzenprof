#!/usr/bin/env bash
# Desinstala ryzenprof. Con --purge borra también tus perfiles y el estado.
set -euo pipefail

PREFIX="${PREFIX:-$HOME/.local}"
PURGE=""
while [ $# -gt 0 ]; do
  case "$1" in
    --prefix) PREFIX="$2"; shift ;;
    --purge)  PURGE=1 ;;
    -h|--help) echo "Uso: ./uninstall.sh [--prefix DIR] [--purge]"; exit 0 ;;
    *) echo "opción desconocida: $1" >&2; exit 1 ;;
  esac
  shift
done

say() { printf '\033[1;34m==>\033[0m %s\n' "$*"; }
run_root() { if [ "$(id -u)" -eq 0 ]; then "$@"; else sudo "$@"; fi; }

pkill -x ryzenprof 2>/dev/null || true

rm -f "$PREFIX/bin/ryzenprof" && say "Binario eliminado"
rm -f "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/ryzenprof.desktop"

if [ -e /etc/sudoers.d/ryzenprof ]; then
  say "Eliminando la regla sudo (puede pedir contraseña)"
  run_root rm -f /etc/sudoers.d/ryzenprof
fi

if [ -n "$PURGE" ]; then
  rm -rf "${XDG_CONFIG_HOME:-$HOME/.config}/ryzenprof" "${XDG_STATE_HOME:-$HOME/.local/state}/ryzenprof"
  say "Configuración y estado eliminados"
else
  say "Tus perfiles se conservan en ~/.config/ryzenprof (usa --purge para borrarlos)"
fi
