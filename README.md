# tidal-esp32

Conecta un ESP32 a TIDAL. Librería no oficial, escrita en Rust.

**Estado:** se conecta al WiFi, inicia sesión con un QR, busca en TIDAL y muestra
tus playlists y favoritos en el monitor serial. Solo lee tu biblioteca, no la
cambia. Todavía no reproduce música.

## Empezar

Sigue la [guía paso a paso](documentos/guia.md): se carga desde el navegador y
no hace falta instalar Rust.

Placa probada: **Waveshare ESP32-S3-Pico** (ESP32-S3R2, 2 MB de PSRAM). El WiFi, el
login y la búsqueda funcionan en ella con el TIDAL real. Las playlists y los
favoritos solo se han probado con respuestas simuladas.

## Cómo está organizado

| Carpeta | Qué hace | ¿Depende de la placa? |
|---|---|---|
| `crates/tidal-core` | Habla con TIDAL: login, renovación de la sesión, búsqueda y biblioteca | No |
| `crates/tidal-consola` | Órdenes, QR y textos del monitor serial | No |
| `firmware` | WiFi, HTTPS, memoria flash y puerto serial del ESP32-S3 | Sí |

`tidal-core` no sabe qué es un ESP32. Para usarla en otro sitio solo hay que
darle una forma de hacer peticiones HTTPS:

```rust
impl Http for MiPlaca {
    fn enviar(&mut self, peticion: &Peticion<'_>) -> Result<Respuesta, String> {
        // enviar la petición y devolver el código HTTP y el cuerpo
    }
}
```

La idea es que más adelante se pueda usar también como librería de Arduino, con
una capa en C que haga de puente.

## Compilar y probar

Las pruebas de la lógica funcionan en cualquier PC con [Rust](https://rustup.rs):

```
cargo test
```

El firmware se compila con Docker, sin instalar nada más (la primera vez descarga
unos 6 GB):

```
./herramientas/compilar.sh
```

El resultado queda en `salida/tidal-esp32s3.bin`.

## Datos privados

El firmware no lleva dentro ninguna clave. El WiFi, las claves de TIDAL y la sesión
se escriben por el monitor serial y se guardan en la placa, **sin cifrar**. Antes de
prestarla o venderla, usa la orden `borrar`.

## Aviso

Este proyecto no tiene relación con TIDAL y usa una interfaz no documentada, que
puede cambiar o dejar de funcionar. Hace falta una suscripción propia. Hacer
muchas peticiones seguidas puede llevar a que TIDAL limite la cuenta.

## Licencia

[MIT](LICENSE). Los créditos de otros proyectos están en [AVISOS.md](AVISOS.md).
