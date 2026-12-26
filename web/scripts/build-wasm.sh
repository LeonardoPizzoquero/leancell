#!/usr/bin/env bash
# Compile leancell to WebAssembly and write the module to web/src/wasm.
# Needs Rust. Where it is missing (the build machine of the site), it is installed first.
set -euo pipefail
cd "$(dirname "$0")/../.."

version=0.2.131 # the same as in web/wasm/Cargo.toml
if ! command -v cargo >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  . "$HOME/.cargo/env"
fi
rustup target add wasm32-unknown-unknown

if [ "$(wasm-bindgen --version 2>/dev/null)" = "wasm-bindgen $version" ]; then
  tool=wasm-bindgen
else
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) platform=x86_64-unknown-linux-musl sum=98086fb6ceb07d67906c476c7d1ea86fa1a0c6b8ccf5d1023acdaf7088fec862 ;;
    MINGW*-x86_64) platform=x86_64-pc-windows-msvc sum=35616827d8492f35aaca103a83ef0fe8a8f6b09b0f3996b892a79b80e5aebae2 ;;
    *) echo "install the tool first: cargo install wasm-bindgen-cli --version $version --locked" >&2; exit 1 ;;
  esac
  folder="$HOME/.cache/leancell-wasm-bindgen"
  name="wasm-bindgen-$version-$platform"
  tool="$folder/$name/wasm-bindgen"
  if [ ! -d "$folder/$name" ]; then
    mkdir -p "$folder"
    curl -sSfL -o "$folder/$name.tar.gz" \
      "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$version/$name.tar.gz"
    echo "$sum  $folder/$name.tar.gz" | sha256sum --check --quiet
    tar -xzf "$folder/$name.tar.gz" -C "$folder"
  fi
fi

cargo build --release --locked -p leancell-web --target wasm32-unknown-unknown
"$tool" --target web --out-dir web/src/wasm \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/leancell_web.wasm"
