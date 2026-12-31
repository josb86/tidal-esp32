use alloc::string::String;
use qrcodegen_no_heap::{QrCode, QrCodeEcc, Version};

// Suficiente para direcciones de hasta unos 200 caracteres.
const VERSION_MAXIMA: Version = Version::new(10);
/// Marco vacío que necesitan los lectores alrededor del QR.
const MARGEN: i32 = 3;

/// Dibuja un QR con caracteres. Cada letra representa dos puntos, uno encima
/// del otro, para que quede cuadrado.
///
/// `fondo_oscuro` indica cómo es la ventana del monitor serial: un QR necesita
/// puntos oscuros sobre fondo claro, así que hay que saber qué color "pinta".
///
/// Devuelve `None` si el texto es demasiado largo.
pub fn dibujar_qr(texto: &str, fondo_oscuro: bool) -> Option<String> {
    let mut temporal = [0u8; VERSION_MAXIMA.buffer_len()];
    let mut salida = [0u8; VERSION_MAXIMA.buffer_len()];
    let qr = QrCode::encode_text(
        texto,
        &mut temporal,
        &mut salida,
        QrCodeEcc::Low,
        Version::MIN,
        VERSION_MAXIMA,
        None,
        true,
    )
    .ok()?;

    let mut dibujo = String::new();
    let fin = qr.size() + MARGEN;
    let mut y = -MARGEN;
    while y < fin {
        for x in -MARGEN..fin {
            // Fuera del QR, get_module devuelve "claro", que es justo el margen.
            let arriba = qr.get_module(x, y) != fondo_oscuro;
            let abajo = qr.get_module(x, y + 1) != fondo_oscuro;
            dibujo.push(match (arriba, abajo) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        dibujo.push('\n');
        y += 2;
    }
    Some(dibujo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tamano_y_margen() {
        let d = dibujar_qr("https://link.tidal.com/ABCDE", true).unwrap();
        let ancho = d.lines().next().unwrap().chars().count();
        assert_eq!(ancho, 25 + 6); // versión 2 (25 puntos) más los márgenes
        assert!(d.lines().all(|l| l.chars().count() == ancho));
        assert!(d.lines().next().unwrap().chars().all(|c| c == '█'));
    }

    #[test]
    fn demasiado_largo() {
        let largo: String = core::iter::repeat_n('a', 1000).collect();
        assert!(dibujar_qr(&largo, true).is_none());
    }
}
