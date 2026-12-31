use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metodo {
    Get,
    Post,
}

/// Una petición lista para enviar. El que implementa [`Http`] solo la transporta.
#[derive(Debug)]
pub struct Peticion<'a> {
    pub metodo: Metodo,
    pub url: &'a str,
    pub cabeceras: &'a [(&'a str, &'a str)],
    /// Vacío en las peticiones GET.
    pub cuerpo: &'a str,
}

#[derive(Debug, Clone)]
pub struct Respuesta {
    /// Código HTTP: 200 es correcto, 401 sesión no válida, etc.
    pub estado: u16,
    pub cuerpo: Vec<u8>,
}

/// Lo único que hay que escribir para llevar la librería a otra placa.
///
/// Un código HTTP de error (400, 401...) NO es un `Err`: se devuelve como una
/// [`Respuesta`] normal. `Err` es solo para cuando no hubo respuesta.
pub trait Http {
    fn enviar(&mut self, peticion: &Peticion<'_>) -> Result<Respuesta, String>;
}

/// Convierte un texto para poder ponerlo en una dirección web:
/// `Café Tacvba` pasa a `Caf%C3%A9%20Tacvba`.
pub fn codificar_url(texto: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut salida = String::with_capacity(texto.len());
    for &b in texto.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            salida.push(b as char);
        } else {
            salida.push('%');
            salida.push(HEX[(b >> 4) as usize] as char);
            salida.push(HEX[(b & 15) as usize] as char);
        }
    }
    salida
}

/// Une pares clave=valor como en un formulario web.
pub(crate) fn formulario(campos: &[(&str, &str)]) -> String {
    let mut salida = String::new();
    for (clave, valor) in campos {
        if !salida.is_empty() {
            salida.push('&');
        }
        salida.push_str(clave);
        salida.push('=');
        salida.push_str(&codificar_url(valor));
    }
    salida
}
