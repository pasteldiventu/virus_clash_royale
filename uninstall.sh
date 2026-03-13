#!/usr/bin/env bash
set -euo pipefail

APP_NAME="virus_joke"
INSTALL_DIR="${HOME}/.local/opt/${APP_NAME}"
BIN_PATH="${HOME}/.local/bin/${APP_NAME}"
DESKTOP_PATH="${HOME}/.local/share/applications/${APP_NAME}.desktop"

rm -f "${BIN_PATH}"
rm -f "${DESKTOP_PATH}"
rm -rf "${INSTALL_DIR}"

echo "Virus Joke removido."
