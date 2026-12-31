//! Lectura del monitor serial (puerto USB-UART, 115200 baudios).
//!
//! Para escribir en el monitor basta con `println!`. Para leer hay que instalar
//! el controlador de ESP-IDF, que va guardando lo que llega.

use std::io::Write;
use std::ptr;
use std::time::{Duration, Instant};

use esp_idf_svc::sys::{self, esp, EspError};
use tidal_consola::{EditorLinea, Tecla};

const PUERTO: sys::uart_port_t = 0;

pub struct Serial {
    editor: EditorLinea,
}

impl Serial {
    pub fn nuevo() -> Result<Self, EspError> {
        // Se llama una sola vez, al arrancar, y nadie más usa este puerto para leer.
        esp!(unsafe { sys::uart_driver_install(PUERTO, 2048, 0, 0, ptr::null_mut(), 0) })?;
        Ok(Serial {
            editor: EditorLinea::default(),
        })
    }

    /// Muestra una pregunta y espera la respuesta.
    pub fn pedir(&mut self, pregunta: &str) -> String {
        self.preguntar(pregunta, false)
    }

    /// Igual que `pedir`, pero en pantalla solo aparecen asteriscos.
    pub fn pedir_secreto(&mut self, pregunta: &str) -> String {
        self.preguntar(pregunta, true)
    }

    fn preguntar(&mut self, pregunta: &str, secreto: bool) -> String {
        print!("{pregunta}");
        let _ = std::io::stdout().flush();
        loop {
            if let Some(linea) = self.leer(Duration::from_secs(1), secreto) {
                return linea;
            }
        }
    }

    /// Devuelve una línea si llega antes de `limite`.
    pub fn leer_linea_hasta(&mut self, limite: Instant) -> Option<String> {
        loop {
            let queda = limite.saturating_duration_since(Instant::now());
            if queda.is_zero() {
                return None;
            }
            if let Some(linea) = self.leer(queda.min(Duration::from_millis(200)), false) {
                return Some(linea);
            }
        }
    }

    /// Procesa como mucho un byte. Devuelve la línea cuando se pulsa Enter.
    fn leer(&mut self, espera: Duration, secreto: bool) -> Option<String> {
        let mut byte = 0u8;
        let tics = (espera.as_millis() as u32 * sys::configTICK_RATE_HZ / 1000).max(1);
        // `byte` tiene justo el tamaño pedido (1) y vive durante toda la llamada.
        let leidos =
            unsafe { sys::uart_read_bytes(PUERTO, ptr::from_mut(&mut byte).cast(), 1, tics) };
        if leidos != 1 {
            return None;
        }
        let mut pantalla = std::io::stdout();
        let linea = match self.editor.recibir(byte) {
            Tecla::Nada => return None,
            Tecla::Eco(b) => {
                // Una letra con tilde llega en varios bytes: un solo asterisco.
                if !secreto {
                    let _ = pantalla.write_all(&[b]);
                } else if b & 0xc0 != 0x80 {
                    let _ = pantalla.write_all(b"*");
                }
                None
            }
            Tecla::Borrar => {
                let _ = pantalla.write_all(b"\x08 \x08");
                None
            }
            Tecla::Linea(l) => {
                let _ = pantalla.write_all(b"\n");
                Some(l)
            }
        };
        let _ = pantalla.flush();
        linea
    }
}
