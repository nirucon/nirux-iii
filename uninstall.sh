#!/usr/bin/env bash
# Remove NIRUX III: the program, its desktop entry and icon.
#
#   ./uninstall.sh           keep settings, progress, high scores and chambers
#   ./uninstall.sh --purge   also remove ~/.config/nirux-iii and the
#                            saved progress, high scores and your chambers
set -euo pipefail
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"
APPS="$DATA/applications"

rm -f "$HOME/.local/bin/nirux-iii" "$APPS/nirux-iii.desktop" "$DATA/icons/hicolor/scalable/apps/nirux-iii.svg"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS" >/dev/null 2>&1 || true

if [[ ${1:-} == --purge ]]; then
  rm -rf "$CONFIG/nirux-iii" "$DATA/nirux-iii"
  printf "Removed NIRUX III, its settings, progress, high scores and your chambers.\n"
else
  printf "Removed NIRUX III. Settings, progress, high scores and your chambers were kept (--purge removes them).\n"
fi
