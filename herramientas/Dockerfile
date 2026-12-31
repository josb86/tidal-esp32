# Todo lo necesario para compilar el firmware, sin instalar nada en el PC:
# ESP-IDF (de Espressif) más el compilador de Rust para los chips Xtensa.
FROM espressif/idf-rust:esp32s3_1.95.0.0 AS rust

FROM espressif/idf:v5.5.5
COPY --from=rust /home/esp/.rustup /home/esp/.rustup
COPY --from=rust /home/esp/.cargo /home/esp/.cargo
ENV RUSTUP_HOME=/home/esp/.rustup \
    CARGO_HOME=/home/esp/.cargo \
    LIBCLANG_PATH=/home/esp/.rustup/toolchains/esp/xtensa-esp32-elf-clang/esp-20.1.1_20250829/esp-clang/lib \
    ESP_IDF_TOOLS_INSTALL_DIR=fromenv \
    ESP_IDF_COMPONENT_MANAGER=off \
    PATH=/home/esp/.cargo/bin:$PATH
