#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if [ -n "${CONTAINER_ENGINE:-}" ]; then
    engine=$CONTAINER_ENGINE
elif command -v docker >/dev/null 2>&1; then
    engine=docker
elif command -v podman >/dev/null 2>&1; then
    engine=podman
else
    echo "Install Docker or Podman to run validation." >&2
    exit 1
fi

"$engine" build -f "$root/containers/validation.Dockerfile" -t webcam-control-validation "$root"
image_id=$("$engine" image inspect --format '{{.Id}}' webcam-control-validation)
cache_id=$(printf '%s\n%s\n' "$root" "$image_id" | sha256sum | cut -c 1-24)
cache_volume="webcam-control-validation-$cache_id"
echo "Validation cache volume: $cache_volume"
"$engine" run --rm -v "$root:/src:ro" -v "$cache_volume:/cache" "$image_id"
