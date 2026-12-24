#!/usr/bin/env sh
# Compila spk y lo copia a ~/.local/bin (o a la carpeta que digas en SPK_DESTINO).
set -e
cd "$(dirname "$0")"
cargo build --release
D="${SPK_DESTINO:-$HOME/.local/bin}"
mkdir -p "$D"
for p in spk spkw; do
    if [ -f "target/release/$p" ]; then
        # con install se puede sustituir aunque esté en uso
        install -m 755 "target/release/$p" "$D/$p"
        echo "$p copiado a $D"
    fi
done
if [ -d android-libs ]; then
    mkdir -p "$D/android-libs"
    cp -R android-libs/. "$D/android-libs/"
    echo "android-libs copiado a $D"
fi
case ":$PATH:" in
    *":$D:"*) ;;
    *) echo "Aviso: $D no está en el PATH" ;;
esac
