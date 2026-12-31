//! El monitor serial.
//!
//! La placa aparece en el PC como dos puertos: el USB-UART (chip CH343, 115200
//! baudios) y el USB propio del ESP32-S3. Se atienden los dos a la vez para que dé
//! igual cuál se abra.
//!
//! Para escribir basta con `println!`: ESP-IDF lo manda a ambos (ver
//! `sdkconfig.defaults`). Para leer hay que instalar un controlador por puerto,
//! que va guardando lo que llega.

use std::io::Write;
use std::ptr;
use std::time::{Duration, Instant};

use esp_idf_svc::sys::{self, esp, EspError};
use tidal_consola::{EditorLinea, Tecla};

const PUERTO: sys::uart_port_t = 0;

extern "C" {
    // Función de ESP-IDF que no viene en las definiciones de `esp-idf-svc`. Hace
    // que lo que se escribe por el USB pase por el controlador; sin ella, el texto
    // que no acaba en salto de línea (las preguntas) no llegaría al PC.
    fn usb_serial_jtag_vfs_use_driver();
}

pub struct Serial {
    editor: EditorLinea,
    /// Si ya se recibió algo, es que alguien está mirando.
    hay_alguien: bool,
}

impl Serial {
    pub fn nuevo() -> Result<Self, EspError> {
        // Se llama una sola vez, al arrancar, y nadie más usa estos puertos para leer.
        esp!(unsafe { sys::uart_driver_install(PUERTO, 2048, 0, 0, ptr::null_mut(), 0) })?;
        let mut usb = sys::usb_serial_jtag_driver_config_t {
            // Aquí tiene que caber el QR completo.
            tx_buffer_size: 8192,
            rx_buffer_size: 2048,
        };
        esp!(unsafe { sys::usb_serial_jtag_driver_install(&mut usb) })?;
        unsafe { usb_serial_jtag_vfs_use_driver() };
        Ok(Serial {
            editor: EditorLinea::default(),
            hay_alguien: false,
        })
    }

    /// Repite un aviso hasta que se pulse Enter por primera vez. Así, al abrir el
    /// monitor siempre se ve algo, aunque la placa arrancara mucho antes.
    pub fn esperar_a_alguien(&mut self, aviso: &str) {
        while !self.hay_alguien {
            println!("{aviso}");
            self.leer_linea_hasta(Instant::now() + Duration::from_secs(5));
        }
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
        let byte = leer_byte(espera)?;
        self.hay_alguien = true;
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

/// Espera un byte de cualquiera de los dos puertos.
fn leer_byte(espera: Duration) -> Option<u8> {
    let limite = Instant::now() + espera;
    let mut byte = 0u8;
    let destino = ptr::from_mut(&mut byte).cast();
    loop {
        // `byte` tiene justo el tamaño pedido (1) y vive durante las dos llamadas.
        // El USB se mira sin esperar; en el UART se espera un tic (10 ms).
        let leidos = unsafe {
            match sys::usb_serial_jtag_read_bytes(destino, 1, 0) {
                1 => 1,
                _ => sys::uart_read_bytes(PUERTO, destino, 1, 1),
            }
        };
        if leidos == 1 {
            return Some(byte);
        }
        if Instant::now() >= limite {
            return None;
        }
    }
}
