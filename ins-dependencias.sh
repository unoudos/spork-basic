#!/usr/bin/env sh
# Instala lo que hace falta para compilar spk y sus destinos en Linux o macOS. Lo que ya está, no se toca.
#   sh ins-dependencias.sh            todo
#   sh ins-dependencias.sh basico     solo lo necesario para compilar spk (sin Kotlin ni Android)
#   sh ins-dependencias.sh android    Kotlin y el SDK de Android por línea de comandos, sin Android Studio (solo Linux)
# En macOS está sin probar, y spk no genera apps para iOS.
set -e
AQUI="$(cd "$(dirname "$0")" && pwd)"
BASE="$HOME/.local/opt"
BIN="$HOME/.local/bin"
KOTLIN=2.2.10
GRADLE=9.8.0
tiene() { command -v "$1" >/dev/null 2>&1; }
SUDO=""; [ "$(id -u)" -ne 0 ] && SUDO="sudo"

echo "== Paquetes del sistema"
if [ "$(uname)" = Darwin ]; then
    xcode-select -p >/dev/null 2>&1 || xcode-select --install
    tiene brew || { echo "Falta Homebrew: instálalo desde https://brew.sh y vuelve a ejecutar esto"; exit 1; }
    tiene git || brew install git
elif tiene apt-get; then
    $SUDO apt-get update
    $SUDO apt-get -o DPkg::Lock::Timeout=600 install -y build-essential pkg-config git curl unzip libgtk-3-dev libwebkit2gtk-4.1-dev libasound2-dev
elif tiene dnf; then
    $SUDO dnf install -y gcc gcc-c++ make pkgconf-pkg-config git curl unzip gtk3-devel webkit2gtk4.1-devel alsa-lib-devel
elif tiene pacman; then
    $SUDO pacman -S --needed --noconfirm base-devel git curl unzip gtk3 webkit2gtk-4.1 alsa-lib
else
    echo "No conozco este gestor de paquetes: instala a mano gcc, git, curl, unzip, GTK 3, WebKitGTK 4.1 y ALSA"
    exit 1
fi

echo "== Rust"
if ! tiene cargo && [ ! -x "$HOME/.cargo/bin/cargo" ]; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
fi

if [ "$1" != basico ]; then
    echo "== Java 17"
    if ! tiene javac || ! javac -version >/dev/null 2>&1; then
        if [ "$(uname)" = Darwin ]; then brew install openjdk@17
        elif tiene apt-get; then $SUDO apt-get -o DPkg::Lock::Timeout=600 install -y openjdk-17-jdk
        elif tiene dnf; then $SUDO dnf install -y java-17-openjdk-devel
        else $SUDO pacman -S --needed --noconfirm jdk17-openjdk
        fi
    fi

    echo "== Kotlin, Gradle y Android"
    if [ "$(uname)" = Darwin ]; then
        tiene kotlinc || brew install kotlin
        tiene gradle || brew install gradle
        [ -d "/Applications/Android Studio.app" ] || brew install --cask android-studio
    else
        mkdir -p "$BASE" "$BIN"
        # baja el zip, lo descomprime en ~/.local/opt y enlaza el programa en ~/.local/bin
        bajar() {
            curl -fL -o "$BASE/descarga.zip" "$1"
            unzip -qo "$BASE/descarga.zip" -d "$BASE"
            rm -f "$BASE/descarga.zip"
            ln -sf "$BASE/$2" "$BIN/$3"
        }
        tiene kotlinc || bajar "https://github.com/JetBrains/kotlin/releases/download/v$KOTLIN/kotlin-compiler-$KOTLIN.zip" kotlinc/bin/kotlinc kotlinc
        tiene gradle || bajar "https://services.gradle.org/distributions/gradle-$GRADLE-bin.zip" "gradle-$GRADLE/bin/gradle" gradle
        if [ "$1" = android ]; then
            SDK="$HOME/Android/Sdk"
            SM="$SDK/cmdline-tools/latest/bin/sdkmanager"
            if [ ! -x "$SM" ]; then
                curl -fL -o "$BASE/descarga.zip" https://dl.google.com/android/repository/commandlinetools-linux_latest.zip
                rm -rf "$BASE/cmdline-tools"
                unzip -qo "$BASE/descarga.zip" -d "$BASE"
                rm -f "$BASE/descarga.zip"
                mkdir -p "$SDK/cmdline-tools"
                rm -rf "$SDK/cmdline-tools/latest"
                mv "$BASE/cmdline-tools" "$SDK/cmdline-tools/latest"
            fi
            # pregunta si aceptas las licencias de Google: contesta tú
            "$SM" --sdk_root="$SDK" --licenses
            "$SM" --sdk_root="$SDK" "platform-tools" "platforms;android-36" "build-tools;36.0.0"
            ln -sf "$SDK/platform-tools/adb" "$BIN/adb"
            # reglas USB para que adb vea el móvil
            if tiene apt-get; then $SUDO apt-get -o DPkg::Lock::Timeout=600 install -y android-sdk-platform-tools-common; fi
        elif [ ! -d "$HOME/Android/Sdk/platform-tools" ]; then
            if tiene snap; then $SUDO snap install android-studio --classic
            else echo "Instala Android Studio desde https://developer.android.com/studio"
            fi
        fi
    fi
    [ -f "$AQUI/android-libs/arm64-v8a/libspkui.so" ] || echo "Aviso: falta android-libs/.../libspkui.so. Sin ella no se hacen apps Android con ventana."
    [ "$1" = android ] || echo "Para Android, abre Android Studio una vez: descarga el SDK y deja crear un móvil virtual."
fi

echo
echo "Listo. Abre una terminal nueva y ejecuta: sh compila.sh"
case ":$PATH:" in *":$BIN:"*) ;; *) echo "Aviso: añade $BIN al PATH" ;; esac
