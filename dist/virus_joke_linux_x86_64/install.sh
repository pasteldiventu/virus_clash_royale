#!/usr/bin/env bash
set -euo pipefail

APP_NAME="virus_joke"
INSTALL_DIR="${HOME}/.local/opt/${APP_NAME}"
BIN_DIR="${HOME}/.local/bin"
DESKTOP_DIR="${HOME}/.local/share/applications"
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

tem_player() {
    command -v mpv >/dev/null 2>&1 || command -v ffplay >/dev/null 2>&1 || command -v mpg123 >/dev/null 2>&1
}

instalar_player_se_precisar() {
    if tem_player; then
        return 0
    fi

    if command -v pacman >/dev/null 2>&1; then
        echo "Nenhum player encontrado. Tentando instalar mpv..."

        if command -v pkexec >/dev/null 2>&1; then
            pkexec pacman -Sy --noconfirm --needed mpv || true
        elif command -v sudo >/dev/null 2>&1; then
            sudo pacman -Sy --noconfirm --needed mpv || true
        fi
    fi

    if ! tem_player; then
        echo "Nenhum player de audio encontrado."
        echo "Instale um destes programas e tente novamente:"
        echo "  sudo pacman -S mpv"
        exit 1
    fi
}

mkdir -p "${INSTALL_DIR}" "${BIN_DIR}" "${DESKTOP_DIR}"

cp "${SCRIPT_DIR}/virus_joke" "${INSTALL_DIR}/virus_joke"
find "${SCRIPT_DIR}" -maxdepth 1 -type f -name '*.mp3' -exec cp {} "${INSTALL_DIR}/" \;
chmod +x "${INSTALL_DIR}/virus_joke"

instalar_player_se_precisar

cat > "${BIN_DIR}/virus_joke" <<EOF
#!/usr/bin/env bash
export VIRUS_JOKE_ASSET_DIR="${INSTALL_DIR}"
exec "${INSTALL_DIR}/virus_joke" "\$@"
EOF
chmod +x "${BIN_DIR}/virus_joke"

cat > "${BIN_DIR}/virus_joke_start" <<EOF
#!/usr/bin/env bash
export VIRUS_JOKE_ASSET_DIR="${INSTALL_DIR}"
nohup "${INSTALL_DIR}/virus_joke" "\$@" >/tmp/virus_joke.log 2>&1 &
EOF
chmod +x "${BIN_DIR}/virus_joke_start"

cat > "${DESKTOP_DIR}/virus_joke.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Virus Joke
Comment=Toca um mp3 uma vez por minuto
Exec=${BIN_DIR}/virus_joke_start
Terminal=false
Categories=AudioVideo;
StartupNotify=false
EOF

echo "Instalado em: ${INSTALL_DIR}"
echo "Comando: ${BIN_DIR}/virus_joke"
echo "Atalho grafico: Virus Joke"
echo
echo "Iniciando o programa..."
"${BIN_DIR}/virus_joke_start"
echo
echo "Para desinstalar, rode: ${SCRIPT_DIR}/uninstall.sh"
