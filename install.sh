#!/usr/bin/env bash
# Instalador de ryzenprof. Sirve tanto desde el código fuente (compila con cargo)
# como desde un tarball de release (usa el binario precompilado que viene al lado).
set -euo pipefail

PREFIX="${PREFIX:-$HOME/.local}"
DO_SUDOERS=""     # yes | no | "" (preguntar si hay terminal)
DO_AUTOSTART=""

usage() {
  cat <<USAGE
Uso: ./install.sh [opciones]

  --prefix DIR     Instala en DIR/bin (por defecto: \$HOME/.local)
  --sudoers        Crea la regla sudo sin contraseña para RyzenAdj
  --no-sudoers     No crea la regla (no pregunta)
  --autostart      Crea el autoarranque XDG (KDE, GNOME, XFCE...)
  --no-autostart   No crea el autoarranque (no pregunta)
  -h, --help       Esta ayuda
USAGE
}

say()  { printf '\033[1;34m==>\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m!!\033[0m  %s\n' "$*" >&2; }
die()  { printf '\033[1;31mxx\033[0m  %s\n' "$*" >&2; exit 1; }

while [ $# -gt 0 ]; do
  case "$1" in
    --prefix)        [ $# -ge 2 ] || die "--prefix necesita un valor"; PREFIX="$2"; shift ;;
    --sudoers)       DO_SUDOERS=yes ;;
    --no-sudoers)    DO_SUDOERS=no ;;
    --autostart)     DO_AUTOSTART=yes ;;
    --no-autostart)  DO_AUTOSTART=no ;;
    -h|--help)       usage; exit 0 ;;
    *)               usage >&2; die "opción desconocida: $1" ;;
  esac
  shift
done

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# ask "<pregunta>" <valor-ya-decidido>  → 0 si sí
ask() {
  case "$2" in yes) return 0 ;; no) return 1 ;; esac
  [ -t 0 ] || return 1
  local r; read -r -p "$1 [s/N] " r
  case "$r" in s|S|y|Y|si|SI|Si|yes) return 0 ;; *) return 1 ;; esac
}

run_root() { if [ "$(id -u)" -eq 0 ]; then "$@"; else sudo "$@"; fi; }

# ---------------------------------------------------------------- binario
if [ -f "$here/Cargo.toml" ]; then
  command -v cargo >/dev/null || die "Falta cargo. Instala Rust con rustup (https://rustup.rs) o usa el tarball de release."
  say "Compilando (cargo build --release)…"
  (cd "$here" && cargo build --release --locked) \
    || die "La compilación falló. Se necesita Rust ≥ 1.89: prueba 'rustup update stable'."
  BIN="$here/target/release/ryzenprof"
elif [ -x "$here/ryzenprof" ]; then
  BIN="$here/ryzenprof"
else
  die "No encuentro ni Cargo.toml ni un binario 'ryzenprof' junto al instalador."
fi

say "Instalando en $PREFIX/bin/ryzenprof"
install -Dm755 "$BIN" "$PREFIX/bin/ryzenprof"
INSTALLED="$PREFIX/bin/ryzenprof"

case ":$PATH:" in
  *":$PREFIX/bin:"*) ;;
  *) warn "$PREFIX/bin no está en tu PATH; añádelo o usa la ruta completa." ;;
esac

# --------------------------------------------------------------- RyzenAdj
RYZENADJ="$(command -v ryzenadj || true)"
if [ -z "$RYZENADJ" ]; then
  warn "RyzenAdj no está instalado. En Arch está en el AUR; en otras distros, compílalo desde"
  warn "https://github.com/FlyGoat/RyzenAdj (revisa allí los requisitos del kernel)."
fi

# ---------------------------------------------------------------- sudoers
setup_sudoers() {
  [ -n "$RYZENADJ" ] || { warn "Se omite la regla sudo: ryzenadj no está instalado."; return; }
  local exe user tmp visudo
  exe="$(readlink -f "$RYZENADJ")"
  user="${SUDO_USER:-$(id -un)}"
  [ "$user" != root ] || { warn "Se omite la regla sudo: ejecútalo como tu usuario normal, no como root."; return; }
  visudo="$(command -v visudo || echo /usr/sbin/visudo)"
  [ -x "$visudo" ] || { warn "Se omite la regla sudo: no encuentro visudo."; return; }

  tmp="$(mktemp)"
  printf '%s ALL=(root) NOPASSWD: %s\n' "$user" "$exe" > "$tmp"
  if ! "$visudo" -cf "$tmp" >/dev/null; then rm -f "$tmp"; die "La regla generada no es válida; no se instala."; fi
  run_root install -m 0440 -o root -g root "$tmp" /etc/sudoers.d/ryzenprof
  rm -f "$tmp"
  say "Regla creada: $user puede ejecutar $exe sin contraseña (/etc/sudoers.d/ryzenprof)."
}

echo
if [ -n "$RYZENADJ" ] && ask "¿Permitir que RyzenAdj se ejecute con sudo sin contraseña? (necesario para cambiar de perfil con un clic)" "$DO_SUDOERS"; then
  setup_sudoers
fi

# -------------------------------------------------------------- autostart
if ask "¿Arrancar la bandeja al iniciar sesión (KDE/GNOME/XFCE)?" "$DO_AUTOSTART"; then
  dir="${XDG_CONFIG_HOME:-$HOME/.config}/autostart"
  mkdir -p "$dir"
  cat > "$dir/ryzenprof.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=ryzenprof
Comment=Selector de perfiles RyzenAdj
Exec=$INSTALLED tray
Terminal=false
DESKTOP
  say "Autoarranque creado en $dir/ryzenprof.desktop"
fi

# ------------------------------------------------------------------ final
echo
say "Comprobación:"
"$INSTALLED" check || warn "Revisa los puntos marcados con ✗ (puedes volver a ejecutar: ryzenprof check)."

cat <<EOM

Listo. Siguientes pasos:
  • Edita tus perfiles:   ryzenprof edit      (los de ejemplo son genéricos: ajústalos a tu equipo)
  • Bandeja:              ryzenprof tray
  • En sway/swayfx añade a ~/.config/sway/config:
        exec $INSTALLED tray
EOM
