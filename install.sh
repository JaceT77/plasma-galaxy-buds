#!/bin/sh
# Build and install galaxybudsd, the QML module and the System Settings module.
# Usage: ./install.sh            build + install to /usr (asks for sudo)
#        ./install.sh --deps     also install build dependencies (Kubuntu/Debian)
#        ./install.sh --uninstall
set -e
cd "$(dirname "$0")"
BUILD="$(pwd)/build"

DEPS="cargo cmake extra-cmake-modules g++ qt6-base-dev qt6-declarative-dev libkf6kcmutils-dev libkf6i18n-dev libkf6coreaddons-dev"

if [ "$1" = "--uninstall" ]; then
    systemctl --user disable --now galaxybudsd.service 2>/dev/null || true
    [ -f "$BUILD/install_manifest.txt" ] && sudo xargs -d '\n' rm -fv < "$BUILD/install_manifest.txt"
    exit 0
fi
[ "$1" = "--deps" ] && sudo apt-get install -y $DEPS

cmake -B "$BUILD" -DCMAKE_INSTALL_PREFIX=/usr -DCMAKE_BUILD_TYPE=Release
cmake --build "$BUILD" -j"$(nproc)"
sudo cmake --install "$BUILD"

systemctl --user daemon-reload
systemctl --user enable galaxybudsd.service
systemctl --user restart galaxybudsd.service
echo
echo "Done. Open System Settings > Galaxy Buds, or run: kcmshell6 kcm_galaxybuds"
