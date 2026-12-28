#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
name="nevernap-logind-$$"
trap 'docker rm -f "$name" >/dev/null 2>&1 || true' EXIT
docker image inspect nevernap-dev >/dev/null 2>&1 || docker build -t nevernap-dev tests/integration
docker run -d --name "$name" --privileged --cgroupns=private --tmpfs /run --tmpfs /tmp \
  -v "$PWD":/src:ro -v nevernap-target:/target -v nevernap-cargo:/usr/local/cargo/registry \
  -e CARGO_TARGET_DIR=/target nevernap-dev /sbin/init >/dev/null
tries=0
until docker exec "$name" systemctl is-active -q systemd-logind; do
  tries=$((tries + 1)); [ "$tries" -lt 60 ] || { echo "systemd-logind did not start" >&2; exit 1; }
  sleep 0.5
done
docker exec -w /src "$name" sh -c "cargo test --locked -q -p nevernap-platform -- --include-ignored && cargo test --locked -q -p nevernap-cli --features sim"
