#!/usr/bin/env bash
# Compila el firmware con Docker y deja un único archivo .bin en salida/.
# Uso:  ./herramientas/compilar.sh
# DOCKER_EXTRA permite añadir opciones a "docker run" (por ejemplo, un proxy).
set -euo pipefail
cd "$(dirname "$0")/.."

docker build -t tidal-esp32-build herramientas
mkdir -p salida

# shellcheck disable=SC2086  # DOCKER_EXTRA son varias opciones separadas
docker run --rm ${DOCKER_EXTRA:-} \
  -v "$PWD":/proyecto -w /proyecto/firmware \
  -v tidal-esp32-cargo:/home/esp/.cargo/registry \
  tidal-esp32-build bash -c '
    set -e
    cargo build --release --locked
    SALIDA=target/xtensa-esp32s3-espidf/release
    # Junta arranque, tabla de particiones y programa: se carga en la dirección 0x0.
    espflash save-image --chip esp32s3 --flash-size 16mb --merge --skip-padding \
      --bootloader $SALIDA/bootloader.bin --partition-table partitions.csv --partition-table-offset 0x8000 \
      $SALIDA/tidal-firmware ../salida/tidal-esp32s3.bin
    # Los archivos los crea Docker: se devuelven al dueño del proyecto.
    chown -R '"$(id -u):$(id -g)"' ../salida target
  '
ls -l salida/tidal-esp32s3.bin
