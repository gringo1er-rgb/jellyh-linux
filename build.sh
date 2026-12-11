#!/usr/bin/env bash
# Construction officielle JellyH Linux : binaire release + smoke test + .deb,
# dans un conteneur Ubuntu 24.04 pour rester compatible avec les LTS.
set -euo pipefail
cd "$(dirname "$0")"
test -d assets/www || { echo "Assets manquants : lancez d'abord python3 prepare_web.py <WGT JellyH TV>"; exit 1; }
docker run --rm --shm-size=1g \
  -v "$PWD":/src -v jellyh-linux-cargo:/root/.cargo -v jellyh-linux-rustup:/root/.rustup -w /src ubuntu:24.04 \
  bash -euo pipefail -c '
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -y -qq --no-install-recommends \
      ca-certificates curl file gcc pkg-config nodejs npm \
      libgtk-3-dev libwebkit2gtk-4.1-dev xvfb dpkg-dev python3 >/dev/null
    if [ ! -x /root/.cargo/bin/cargo ]; then
      curl --proto "=https" -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable >/dev/null
    fi
    . /root/.cargo/env
    rustup default stable >/dev/null 2>&1 || rustup toolchain install stable --profile minimal
    cargo build --release
    JELLYH_BIN=target/release/jellyh bash tests/run_smoke.sh
    bash packaging/build_deb.sh
    ls -l out/
  '
