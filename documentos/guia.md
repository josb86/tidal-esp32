# Guía paso a paso

Para la **Waveshare ESP32-S3-Pico**. Necesitas un PC con Chrome o Edge (en el
teléfono no funciona) y un cable USB-C que transmita datos.

> Cargar este programa **borra el que tenga la placa**. Si la usas en otro
> proyecto, asegúrate de poder volver a cargarlo después.

## 1. Cargar el programa

1. Descarga `tidal-esp32s3.bin` en el PC, desde la página de
   [Releases](https://github.com/josb86/tidal-esp32/releases).
2. Conecta la placa por USB.
3. Abre <https://espressif.github.io/esptool-js/>.
4. En la sección **Program**, elige la velocidad 460800 y pulsa **Connect**.
5. Elige el puerto. La placa puede mostrar dos (uno con **CH343** o
   **USB-Enhanced-SERIAL** y otro con **JTAG**): sirve cualquiera.
6. En **Flash Address** escribe `0x0` y elige el archivo `tidal-esp32s3.bin`.
7. Pulsa **Program** y espera a que termine.
8. Pulsa **Disconnect** y luego el botón **RESET** de la placa.

Si no conecta: mantén pulsado **BOOT**, pulsa y suelta **RESET**, suelta **BOOT** e
inténtalo otra vez.

No hace falta usar "Erase Flash" ni marcar "Erase all". Si no lo usas, al cargar una versión nueva se
conservan el WiFi y la sesión.

## 2. Abrir el monitor serial

La consola de la página anterior solo muestra texto, no deja escribir. Usa esta otra:

1. Abre <https://googlechromelabs.github.io/serial-terminal/>.
2. Deja la velocidad en **115200** y las demás opciones como están.
3. Si la otra página sigue abierta, ciérrala: solo una puede usar el puerto.
4. Pulsa **Connect** y elige el puerto. Cada cinco segundos aparecerá:

```
tidal-esp32 listo. Pulsa Enter para empezar.
```

5. Haz clic en la ventana negra y pulsa Enter.

También sirve el monitor serial de Arduino, a 115200 baudios. Si allí el fondo es
claro, el QR saldrá con los colores al revés: se arregla con `i`, como se explica abajo.

## 3. Configurar

Escribe cada orden y pulsa Enter.

**`wifi`** pide el nombre de la red y la clave. Tiene que ser una red de 2,4 GHz: el
ESP32-S3 no ve las de 5 GHz. Con `redes` puedes ver las que encuentra.

**`claves`** pide el `client_id` y el `client_secret`. Identifican a la aplicación,
no a tu cuenta, y este proyecto no trae ninguno. Si ya usas la librería
[tidalapi](https://github.com/EbbLabs/python-tidal) en otro equipo, puedes ver los
que utiliza ejecutando allí, con el mismo Python que la tiene instalada:

```
python3 -c "import tidalapi; c = tidalapi.Config(); print(c.client_id); print(c.client_secret)"
```

No los publiques en ningún sitio.

**`login`** muestra un QR. Escanéalo con el teléfono donde tienes TIDAL y aprueba el
acceso. Si el QR no se lee, escribe `i` y Enter para invertir los colores, o abre
a mano la dirección que aparece debajo.

Todo queda guardado: la próxima vez que enciendas la placa se conecta sola.

## 4. Buscar

```
buscar soda stereo
```

## 5. Ver tu biblioteca

```
playlists
lista 1
favoritos
```

`playlists` muestra numeradas las que creaste y las que guardaste. `lista` abre una
por su número, o por el `id` que aparece al buscar. Las listas largas salen de 20 en
20: escribe `mas` para seguir.

La placa solo lee tu biblioteca: no añade ni borra nada.

## Todas las órdenes

| Orden | Qué hace |
|---|---|
| `wifi` | Elegir la red WiFi y su clave |
| `redes` | Ver las redes cercanas |
| `claves` | Poner el client_id y el client_secret |
| `login` | Iniciar sesión con el QR |
| `buscar <texto>` | Buscar en TIDAL |
| `playlists` | Ver tus playlists |
| `lista <número>` | Ver las canciones de una playlist (vale también su `id`) |
| `favoritos` | Ver tus canciones favoritas |
| `favoritos albumes` | Ver tus álbumes favoritos |
| `favoritos artistas` | Ver tus artistas favoritos |
| `mas` | Seguir viendo la última lista |
| `estado` | Ver qué está configurado y la memoria libre |
| `salir` | Olvidar la sesión de TIDAL |
| `borrar` | Borrar todo lo guardado en la placa |

## Si algo falla

| Qué ves | Qué hacer |
|---|---|
| Nada en el monitor | Desconecta y vuelve a conectar el cable, abre el monitor otra vez y espera cinco segundos. Si sigue igual, prueba el otro puerto |
| `No se pudo conectar` | Revisa la clave y que la red sea de 2,4 GHz |
| `TIDAL no acepta el client_id o el client_secret` | Vuelve a escribir `claves` |
| `TIDAL respondió 403` | TIDAL rechaza la petición: abre un aviso con el texto completo |
| `ESP_ERR_HTTP_CONNECT` | La red no tiene internet o bloquea la conexión |

Al pedir ayuda, copia el texto del monitor, pero **sin** el código de
inicio de sesión ni tus claves.
