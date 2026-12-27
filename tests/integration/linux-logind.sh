#!/bin/sh
# Runs the platform tests, including the ones that take real inhibitor locks, against systemd-logind in a container.
set -eu
cd "$(dirname "$0")/../.."
name="neversnap-logind-$$"
trap 'docker rm -f "$name" >/dev/null 2>&1 || true' EXIT
docker image inspect neversnap-dev >/dev/null 2>&1 || docker build -t neversnap-dev tests/integration
docker run -d --name "$name" --privileged --cgroupns=private --tmpfs /run --tmpfs /tmp \
  -v "$PWD":/src:ro -v neversnap-target:/target -v neversnap-cargo:/usr/local/cargo/registry \
  -e CARGO_TARGET_DIR=/target neversnap-dev /sbin/init >/dev/null
tries=0
until docker exec "$name" systemctl is-active -q systemd-logind; do
  tries=$((tries + 1)); [ "$tries" -lt 60 ] || { echo "systemd-logind did not start" >&2; exit 1; }
  sleep 0.5
done
docker exec -w /src "$name" cargo test --locked -q -p neversnap-platform -- --include-ignored
