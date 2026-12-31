# tidal-esp32

Conecta un ESP32 a TIDAL. Librería no oficial, escrita en Rust.

**Estado:** primera versión. Se conecta al WiFi, inicia sesión con un QR y busca
canciones, álbumes, artistas y playlists desde el monitor serial. Todavía no
reproduce música.

## Para qué sirve

TIDAL no ofrece una forma sencilla de usar su catálogo desde un microcontrolador.
Las librerías que existen, como tidalapi, están hechas para Python y un ordenador.
Este proyecto lleva las funciones básicas a una placa de pocos euros, sin
Raspberry Pi ni PC de por medio. Puede servir como base para:

- un mando con pantalla y encoder para buscar música;
- la parte de TIDAL de un reproductor o *streamer* casero;
- aprender cómo un ESP32 hace peticiones HTTPS y guarda una sesión, en Rust.

## Qué hace

| Función | Estado |
|---|---|
| Conectarse al WiFi y recordar la red | Funciona |
| Iniciar sesión escaneando un QR, sin escribir la contraseña de TIDAL en la placa | Funciona |
| Buscar canciones, álbumes, artistas y playlists | Funciona |
| Manejarlo todo desde el monitor serial, por cualquiera de los dos puertos USB | Funciona |
| Renovar sola la sesión cuando caduca | Hecho, probado solo en simulación |
| Reproducir música | Todavía no |
| Usarla como librería de Arduino | Todavía no |

Así se ve una búsqueda:

```
> buscar soda stereo

ÁLBUMES
  Canción Animal (Remastered) - Soda Stereo (1990), 10 canciones  id 3347132
  Sueño Stereo (Remastered) - Soda Stereo (1995), 12 canciones  id 3347134

ARTISTAS
  Soda Stereo  id 3633734
```

## Empezar

Sigue la [guía paso a paso](documentos/guia.md): se carga desde el navegador y
no hace falta instalar Rust.

Placa probada: **Waveshare ESP32-S3-Pico** (ESP32-S3R2, 2 MB de PSRAM). El WiFi, el
login y la búsqueda funcionan en ella con el TIDAL real.

## Cómo está organizado

| Carpeta | Qué hace | ¿Depende de la placa? |
|---|---|---|
| `crates/tidal-core` | Habla con TIDAL: login, renovación de la sesión y búsqueda | No |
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

## En qué está basado

- [tidalapi](https://github.com/EbbLabs/python-tidal), la librería de Python para
  TIDAL, es la inspiración: la idea es ofrecer algo parecido en un ESP32. No se ha
  copiado ni traducido su código, que tiene otra licencia (LGPL).
- [tidalrs](https://github.com/phayes/tidalrs), una librería de Rust con licencia
  MIT. De ella salen las direcciones, los parámetros y los formatos de TIDAL.
- [ESP-IDF](https://github.com/espressif/esp-idf), el sistema oficial de Espressif
  para el ESP32, y [esp-idf-svc](https://github.com/esp-rs/esp-idf-svc), que permite
  usarlo desde Rust. Se encargan del WiFi, el HTTPS y la memoria flash.
- [qrcodegen](https://github.com/nayuki/QR-Code-generator), que genera el QR.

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
