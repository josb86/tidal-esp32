use alloc::string::String;
use alloc::vec::Vec;

/// Qué hacer después de recibir un byte por el puerto serial.
#[derive(Debug, PartialEq, Eq)]
pub enum Tecla {
    /// Nada que mostrar.
    Nada,
    /// Repetir este byte en pantalla para que se vea lo que se escribe.
    Eco(u8),
    /// Borrar el último carácter de la pantalla.
    Borrar,
    /// Se pulsó Enter: esta es la línea completa.
    Linea(String),
}

/// Junta los bytes que llegan por el puerto serial hasta formar una línea.
///
/// Funciona con monitores que mandan cada tecla al momento (el del navegador)
/// y con los que mandan la línea entera (el de Arduino), sea cual sea el final
/// de línea que usen.
#[derive(Default)]
pub struct EditorLinea {
    bytes: Vec<u8>,
    ultimo_fue_cr: bool,
    escape: Escape,
}

/// Las flechas y otras teclas especiales llegan como ESC [ ... letra. Se ignoran.
#[derive(Default, PartialEq)]
enum Escape {
    #[default]
    No,
    Inicio,
    Secuencia,
}

const LARGO_MAXIMO: usize = 512;

impl EditorLinea {
    pub fn recibir(&mut self, byte: u8) -> Tecla {
        // Windows termina las líneas con dos bytes (CR y LF): el LF sobra.
        let tras_cr = core::mem::replace(&mut self.ultimo_fue_cr, byte == b'\r');

        match self.escape {
            Escape::Inicio => {
                self.escape = if matches!(byte, b'[' | b'O') {
                    Escape::Secuencia
                } else {
                    Escape::No
                };
                return Tecla::Nada;
            }
            Escape::Secuencia => {
                if (0x40..=0x7e).contains(&byte) {
                    self.escape = Escape::No;
                }
                return Tecla::Nada;
            }
            Escape::No => {}
        }

        match byte {
            b'\n' if tras_cr => Tecla::Nada,
            b'\r' | b'\n' => {
                let bytes = core::mem::take(&mut self.bytes);
                Tecla::Linea(String::from_utf8_lossy(&bytes).trim().into())
            }
            0x1b => {
                self.escape = Escape::Inicio;
                Tecla::Nada
            }
            0x08 | 0x7f => {
                // Una letra con tilde ocupa varios bytes: se quitan todos.
                let mut borrado = false;
                while let Some(b) = self.bytes.pop() {
                    borrado = true;
                    if b & 0xc0 != 0x80 {
                        break;
                    }
                }
                if borrado {
                    Tecla::Borrar
                } else {
                    Tecla::Nada
                }
            }
            0..=0x1f => Tecla::Nada,
            _ if self.bytes.len() >= LARGO_MAXIMO => Tecla::Nada,
            _ => {
                self.bytes.push(byte);
                Tecla::Eco(byte)
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use alloc::vec;

    fn lineas(entrada: &[u8]) -> Vec<String> {
        let mut e = EditorLinea::default();
        entrada
            .iter()
            .filter_map(|b| match e.recibir(*b) {
                Tecla::Linea(l) => Some(l),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn acepta_cualquier_final_de_linea() {
        assert_eq!(
            lineas(b"uno\rdos\ntres\r\ncuatro\r"),
            vec!["uno", "dos", "tres", "cuatro"]
        );
        assert_eq!(lineas(b"\r\n\r\n"), vec!["", ""]);
    }

    #[test]
    fn borrar_quita_la_letra_entera() {
        assert_eq!(lineas("cañ\u{7f}sa\r".as_bytes()), vec!["casa"]);
        assert_eq!(EditorLinea::default().recibir(0x7f), Tecla::Nada);
    }

    #[test]
    fn ignora_flechas() {
        assert_eq!(lineas(b"a\x1b[Ab\x1b[3~c\r"), vec!["abc"]);
    }
}
