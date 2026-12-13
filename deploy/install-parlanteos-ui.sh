#!/usr/bin/env bash
set -Eeuo pipefail

BIN="${1:-}"
if [[ -z "$BIN" || ! -f "$BIN" ]]; then
  echo "Uso: sudo $0 /ruta/al/binario/kiosk-ui" >&2
  exit 2
fi
if [[ "$(id -u)" -ne 0 ]]; then
  echo "Ejecuta este instalador con sudo." >&2
  exit 1
fi
if ! id parlanteos >/dev/null 2>&1; then
  echo "No existe el usuario parlanteos; crea/verifica la cuenta antes de instalar." >&2
  exit 1
fi

install -d -o parlanteos -g parlanteos -m 0755 /opt/parlanteos/bin /var/lib/parlanteos
install -o root -g root -m 0755 "$BIN" /opt/parlanteos/bin/kiosk-ui
install -o root -g root -m 0644 "$(dirname "$0")/systemd/parlanteos-ui.service" /etc/systemd/system/parlanteos-ui.service
SYSTEMCTL_PATH="$(command -v systemctl)"
printf 'parlanteos ALL=(root) NOPASSWD: %s start bluetooth, %s stop bluetooth\\n' "$SYSTEMCTL_PATH" "$SYSTEMCTL_PATH" > /etc/sudoers.d/parlanteos-bluetooth
chmod 0440 /etc/sudoers.d/parlanteos-bluetooth
visudo -cf /etc/sudoers.d/parlanteos-bluetooth
systemctl daemon-reload

echo "Binario y unidad instalados."
echo "NO se habilitó ni inició ningún servicio."
echo "Para activarlo manualmente cuando hayas probado la UI:"
echo "  sudo systemctl enable --now parlanteos-ui.service"
echo "Logs:"
echo "  journalctl -u parlanteos-ui.service -f"
