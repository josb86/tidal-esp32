//! Firmware de ejemplo: WiFi, inicio de sesión en TIDAL con QR y búsqueda,
//! todo desde el monitor serial.
//!
//! Aquí se une la lógica de TIDAL (`tidal-core`) con la placa. Cada archivo se
//! ocupa de una cosa:
//! - `serial.rs`: leer lo que se escribe en el monitor serial.
//! - `wifi.rs`: conectarse a la red.
//! - `red.rs`: peticiones HTTPS.
//! - `almacen.rs`: guardar datos en la memoria flash.

mod almacen;
mod red;
mod serial;
mod wifi;

use std::time::{Duration, Instant};

use almacen::Almacen;
use anyhow::Result;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sys;
use red::RedEsp;
use serial::Serial;
use tidal_consola::{dibujar_qr, mostrar_resultados, Orden};
use tidal_core::{Cliente, Error, EstadoLogin};
use wifi::Wifi;

/// Resultados de cada tipo que se piden en una búsqueda.
const RESULTADOS_POR_TIPO: u32 = 5;

const AYUDA: &str = "
Órdenes (escribe una y pulsa Enter):
  wifi            elegir la red WiFi y su clave
  redes           ver las redes WiFi cercanas
  claves          poner el client_id y el client_secret de TIDAL
  login           iniciar sesión en TIDAL con un QR
  buscar <texto>  buscar canciones, álbumes, artistas y playlists
  estado          ver qué está configurado
  salir           olvidar la sesión de TIDAL
  borrar          borrar todo lo guardado en la placa
  ayuda           ver esta lista";

fn main() -> Result<()> {
    // Necesario para que el enlazador incluya unos parches de ESP-IDF.
    sys::link_patches();

    let perifericos = Peripherals::take()?;
    let eventos = EspSystemEventLoop::take()?;
    let particion = EspDefaultNvsPartition::take()?;

    let mut app = App {
        serial: Serial::nuevo()?,
        almacen: Almacen::nuevo(particion)?,
        wifi: Wifi::nuevo(perifericos.modem, eventos)?,
        cliente: None,
    };
    app.arrancar();
    loop {
        app.atender_orden();
    }
}

struct App {
    serial: Serial,
    almacen: Almacen,
    wifi: Wifi,
    /// Existe solo cuando ya se pusieron las claves de TIDAL.
    cliente: Option<Cliente>,
}

impl App {
    fn arrancar(&mut self) {
        println!("\n=== tidal-esp32 {} ===", env!("CARGO_PKG_VERSION"));
        self.cargar_cliente();
        if self.almacen.wifi().is_some() {
            self.conectar_wifi();
        }
        self.serial
            .esperar_a_alguien("tidal-esp32 listo. Pulsa Enter para empezar.");
        self.ayuda();
    }

    fn ayuda(&self) {
        println!("{AYUDA}");
        self.siguiente_paso();
    }

    fn atender_orden(&mut self) {
        let linea = self.serial.pedir("\n> ");
        let resultado = match Orden::leer(&linea) {
            Orden::Vacia | Orden::Ayuda => {
                self.ayuda();
                Ok(())
            }
            Orden::Estado => {
                self.estado();
                Ok(())
            }
            Orden::Redes => self.redes(),
            Orden::Wifi => self.configurar_wifi(),
            Orden::Claves => self.configurar_claves(),
            Orden::Login => self.login(),
            Orden::Buscar(texto) => self.buscar(texto),
            Orden::Salir => self.salir(),
            Orden::BorrarTodo => self.borrar_todo(),
            Orden::Desconocida(o) => {
                println!("No conozco la orden \"{o}\". Escribe: ayuda");
                Ok(())
            }
        };
        // Un fallo no detiene la placa: se muestra y se espera otra orden.
        if let Err(e) = resultado {
            println!("Error: {e}");
        }
    }

    /// Dice qué falta por configurar.
    fn siguiente_paso(&self) {
        let paso = if self.almacen.wifi().is_none() {
            "escribe: wifi"
        } else if self.cliente.is_none() {
            "escribe: claves"
        } else if !self.hay_sesion() {
            "escribe: login"
        } else {
            "todo listo, prueba: buscar soda stereo"
        };
        println!("\nSiguiente paso: {paso}");
    }

    fn hay_sesion(&self) -> bool {
        self.cliente.as_ref().is_some_and(|c| c.sesion().is_some())
    }

    fn cargar_cliente(&mut self) {
        self.cliente = self
            .almacen
            .credenciales()
            .map(|c| Cliente::nuevo(c, self.almacen.sesion()));
    }

    fn estado(&self) {
        let si_no = |v: bool| if v { "sí" } else { "no" };
        match self.almacen.wifi() {
            Some((red, _)) => println!("Red WiFi:         {red}"),
            None => println!("Red WiFi:         sin configurar"),
        }
        match self.wifi.ip() {
            Some(ip) => println!("Conectado:        sí, con IP {ip}"),
            None => println!("Conectado:        no"),
        }
        println!("Claves de TIDAL:  {}", si_no(self.cliente.is_some()));
        println!("Sesión de TIDAL:  {}", si_no(self.hay_sesion()));
        // Solo consulta contadores del sistema, no toca memoria ajena.
        let (interna, psram) = unsafe {
            (
                sys::heap_caps_get_free_size(sys::MALLOC_CAP_INTERNAL),
                sys::heap_caps_get_free_size(sys::MALLOC_CAP_SPIRAM),
            )
        };
        println!(
            "Memoria libre:    {} KB interna, {} KB PSRAM",
            interna / 1024,
            psram / 1024
        );
        self.siguiente_paso();
    }

    fn redes(&mut self) -> Result<()> {
        println!("Buscando redes...");
        let redes = self.wifi.buscar_redes()?;
        if redes.is_empty() {
            println!("No se encontró ninguna. La placa solo ve redes de 2,4 GHz.");
        }
        for (nombre, senal) in redes {
            println!("  {nombre}  ({senal} dBm)");
        }
        Ok(())
    }

    fn configurar_wifi(&mut self) -> Result<()> {
        println!("La placa solo funciona con redes de 2,4 GHz.");
        let red = self.serial.pedir("Nombre de la red: ");
        if red.is_empty() {
            println!("Cancelado.");
            return Ok(());
        }
        let clave = self.serial.pedir_secreto("Clave (vacía si es abierta): ");
        self.almacen.guardar_wifi(&red, &clave)?;
        if self.conectar_wifi() {
            self.siguiente_paso();
        }
        Ok(())
    }

    fn conectar_wifi(&mut self) -> bool {
        let Some((red, clave)) = self.almacen.wifi() else {
            println!("Primero configura la red. Escribe: wifi");
            return false;
        };
        println!("Conectando a {red}...");
        match self.wifi.conectar(&red, &clave) {
            Ok(ip) => {
                println!("Conectado. IP de la placa: {ip}");
                true
            }
            Err(e) => {
                println!("No se pudo conectar ({e}).");
                println!("Revisa el nombre, la clave y que la red sea de 2,4 GHz.");
                false
            }
        }
    }

    /// Comprueba el WiFi y, si se cayó, intenta recuperarlo.
    fn hay_wifi(&mut self) -> bool {
        self.wifi.ip().is_some() || self.conectar_wifi()
    }

    fn configurar_claves(&mut self) -> Result<()> {
        println!("Son las claves de la aplicación, no tu usuario de TIDAL (ver la guía).");
        let id = self.serial.pedir("client_id: ");
        let secreto = self.serial.pedir_secreto("client_secret: ");
        if id.is_empty() || secreto.is_empty() {
            println!("Cancelado: hacen falta las dos.");
            return Ok(());
        }
        self.almacen.guardar_credenciales(&id, &secreto)?;
        // Una sesión solo vale para las claves con las que se creó.
        self.almacen.guardar_sesion(None)?;
        self.cargar_cliente();
        println!("Claves guardadas en la placa.");
        self.siguiente_paso();
        Ok(())
    }

    fn login(&mut self) -> Result<()> {
        if self.cliente.is_none() {
            println!("Primero pon las claves. Escribe: claves");
            return Ok(());
        }
        if !self.hay_wifi() {
            return Ok(());
        }
        let Some(cliente) = self.cliente.as_mut() else {
            return Ok(());
        };

        println!("Pidiendo un código a TIDAL...");
        let codigo = cliente.pedir_codigo(&mut RedEsp)?;
        let limite = Instant::now() + Duration::from_secs(codigo.caduca_en.into());
        let mut espera = Duration::from_secs(codigo.intervalo.into());

        let mut fondo_oscuro = self.almacen.fondo_oscuro();
        mostrar_qr(&codigo.url, fondo_oscuro);
        println!("Escanea el QR o abre: {}", codigo.url);
        println!("Código: {}", codigo.codigo);
        println!("Si el QR no se lee, escribe i y Enter para invertir los colores.");
        println!("Para cancelar, escribe c y Enter. Esperando a que lo apruebes...");

        loop {
            // Mientras espera, sigue atendiendo lo que se escriba.
            let siguiente = Instant::now() + espera;
            while let Some(linea) = self.serial.leer_linea_hasta(siguiente) {
                match linea.as_str() {
                    "i" | "I" => {
                        fondo_oscuro = !fondo_oscuro;
                        self.almacen.guardar_fondo_oscuro(fondo_oscuro)?;
                        mostrar_qr(&codigo.url, fondo_oscuro);
                    }
                    "c" | "C" => {
                        println!("Cancelado.");
                        return Ok(());
                    }
                    _ => {}
                }
            }
            if Instant::now() >= limite {
                return Err(Error::CodigoCaducado.into());
            }
            match cliente.consultar_codigo(&mut RedEsp, &codigo) {
                Ok(EstadoLogin::Pendiente) => {}
                Ok(EstadoLogin::MasDespacio) => espera += Duration::from_secs(5),
                Ok(EstadoLogin::Aprobado) => break,
                // Un corte de red momentáneo no invalida el código.
                Err(Error::Red(e)) => println!("Sin respuesta ({e}), sigo intentando..."),
                Err(e) => return Err(e.into()),
            }
        }
        guardar_si_cambio(&self.almacen, cliente)?;
        println!("\n¡Sesión iniciada! Queda guardada en la placa.");
        self.siguiente_paso();
        Ok(())
    }

    fn buscar(&mut self, texto: &str) -> Result<()> {
        if texto.is_empty() {
            println!("Escribe qué buscar, por ejemplo: buscar soda stereo");
            return Ok(());
        }
        if !self.hay_sesion() {
            println!("Todavía falta algo antes de buscar.");
            self.siguiente_paso();
            return Ok(());
        }
        if !self.hay_wifi() {
            return Ok(());
        }
        let Some(cliente) = self.cliente.as_mut() else {
            return Ok(());
        };
        println!("Buscando \"{texto}\"...");
        let inicio = Instant::now();
        let resultado = cliente.buscar(&mut RedEsp, texto, RESULTADOS_POR_TIPO);
        // Al buscar, la sesión pudo renovarse o dejar de valer.
        guardar_si_cambio(&self.almacen, cliente)?;
        let mut salida = String::new();
        mostrar_resultados(&resultado?, &mut salida)?;
        println!("{salida}");
        println!("({:.1} segundos)", inicio.elapsed().as_secs_f32());
        Ok(())
    }

    fn salir(&mut self) -> Result<()> {
        self.almacen.guardar_sesion(None)?;
        self.cargar_cliente();
        println!("Sesión borrada de la placa.");
        Ok(())
    }

    fn borrar_todo(&mut self) -> Result<()> {
        let r = self
            .serial
            .pedir("Se borrarán el WiFi, las claves y la sesión. Escribe si para confirmar: ");
        if !matches!(r.to_lowercase().as_str(), "si" | "sí") {
            println!("No se borró nada.");
            return Ok(());
        }
        self.almacen.borrar_todo()?;
        self.cliente = None;
        self.wifi.desconectar()?;
        println!("Borrado.");
        self.siguiente_paso();
        Ok(())
    }
}

fn guardar_si_cambio(almacen: &Almacen, cliente: &mut Cliente) -> Result<()> {
    if cliente.sesion_cambiada() {
        almacen.guardar_sesion(cliente.sesion())?;
    }
    Ok(())
}

fn mostrar_qr(url: &str, fondo_oscuro: bool) {
    if let Some(qr) = dibujar_qr(url, fondo_oscuro) {
        println!("\n{qr}");
    }
}
