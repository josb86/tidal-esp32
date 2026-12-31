# tidal-esp32

Conecta un ESP32 a TIDAL. Librería no oficial, escrita en Rust.

**Estado:** se conecta al WiFi, inicia sesión con un QR, busca en TIDAL y muestra
tus playlists y favoritos en el monitor serial. Solo lee tu biblioteca, no la
cambia. Todavía no reproduce música.

## Para qué sirve

Permite usar tu cuenta de TIDAL desde un microcontrolador.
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
| Ver tus playlists, sus canciones y tus favoritos | Hecho, probado solo en simulación |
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
no hace falta instalar Rust. En resumen:

1. Cargar el programa en la placa desde Chrome o Edge.
2. Abrir el monitor serial y escribir `wifi` para conectarla a tu red.
3. [Obtener el client_id y el client_secret](#obtener-el-client_id-y-el-client_secret)
   en un ordenador y ponerlos con `claves`.
4. Escribir `login` y escanear el QR con el teléfono donde tienes TIDAL.
5. Buscar, por ejemplo: `buscar soda stereo`.

Placa probada: **Waveshare ESP32-S3-Pico** (ESP32-S3R2, 2 MB de PSRAM). El WiFi, el
login y la búsqueda funcionan en ella con el TIDAL real. Las playlists y los
favoritos solo se han probado con respuestas simuladas.

## Obtener el client_id y el client_secret

Antes de iniciar sesión, la placa te pedirá dos claves. Solo hay que ponerlas una vez.

### Qué son

TIDAL quiere saber dos cosas: qué **aplicación** se conecta y qué **persona** la usa.

- El `client_id` y el `client_secret` identifican a la aplicación. Son dos textos
  largos de letras, números y símbolos.
- Tu cuenta se identifica después, al escanear el QR. Tu correo y tu contraseña de
  TIDAL **no** se escriben nunca en la placa.

Este proyecto no trae esas claves porque no son suyas y el código es público. La forma
probada de obtenerlas es usar las que lleva dentro la librería de Python
[tidalapi](https://github.com/EbbLabs/python-tidal). Hace falta un ordenador, solo
para este paso.

### En Windows

1. Instala Python 3.11 o más nuevo desde [python.org](https://www.python.org/downloads/).
2. Abre el menú Inicio, escribe `powershell` y pulsa Enter.
3. Copia esta línea, pégala en la ventana y pulsa Enter. Instala tidalapi:

   ```
   py -m pip install tidalapi
   ```

4. Haz lo mismo con esta, que muestra las dos claves:

   ```
   py -c "import tidalapi; c = tidalapi.Config(); print('client_id:    ', c.client_id); print('client_secret:', c.client_secret)"
   ```

### En Linux, Raspberry Pi o Mac

Hace falta Python 3.11 o más nuevo (se ve con `python3 --version`). Abre una terminal
y ejecuta estas líneas, una por una:

```
python3 -m venv claves-tidal
claves-tidal/bin/pip install tidalapi
claves-tidal/bin/python -c "import tidalapi; c = tidalapi.Config(); print('client_id:    ', c.client_id); print('client_secret:', c.client_secret)"
```

La primera crea una carpeta aparte llamada `claves-tidal`, para no tocar nada del
sistema. Al terminar puedes borrarla. Si la primera línea falla en Debian, Ubuntu o
Raspberry Pi OS, ejecuta antes `sudo apt install python3-venv`.

### Qué tiene que salir

```
client_id:     (un texto corto)
client_secret: (un texto más largo, a menudo acabado en =)
```

Estos comandos no se conectan a tu cuenta ni piden contraseña.

### Ponerlas en la placa

1. En el monitor serial de la placa, escribe `claves` y pulsa Enter.
2. Pega el `client_id` y pulsa Enter.
3. Pega el `client_secret` y pulsa Enter. En pantalla solo se ven asteriscos.
4. Escribe `login` y escanea el QR.

Copia cada clave entera, sin espacios y con el `=` final si lo tiene. No copies los
nombres `client_id:` ni `client_secret:`.

### Si algo falla

| Qué pasa | Qué hacer |
|---|---|
| `py` o `python3` no se reconoce | Python no está instalado. Instálalo y abre una ventana nueva |
| `No module named tidalapi` | La instalación no terminó bien. Repite el paso de `pip install` |
| `No matching distribution found` | Tu Python es anterior al 3.11. Instala uno más nuevo |
| La placa dice `TIDAL no acepta el client_id o el client_secret` | Escribe `claves` y pégalas otra vez. Si sigue igual, actualiza tidalapi con `pip install --upgrade tidalapi` y repite: puede que hayan cambiado |

### Ten en cuenta

- No publiques estas claves en GitHub, foros ni capturas de pantalla.
- No las ha emitido TIDAL para este proyecto, así que podrían dejar de funcionar.
- TIDAL también da claves propias en su [portal para
  desarrolladores](https://developer.tidal.com). No hemos comprobado si sirven aquí:
  están pensadas para su interfaz oficial, y este proyecto usa otra.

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

## En qué está basado

- [tidalapi](https://github.com/EbbLabs/python-tidal), la librería de Python para
  TIDAL, es la inspiración: la idea es ofrecer algo parecido en un ESP32. No se ha
  copiado ni traducido su código, que tiene otra licencia (LGPL).
- [tidalrs](https://github.com/phayes/tidalrs), una librería de Rust con licencia
  MIT. De ella salen las direcciones, los parámetros y los formatos de TIDAL.
- [ESP-IDF](https://github.com/espressif/esp-idf), el sistema oficial de Espressif
  para el ESP32, y [esp-idf-svc](https://github.com/esp-rs/esp-idf), que permite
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
