use alloc::string::String;
use core::fmt::{self, Write};
use tidal_core::{Album, Artista, Cancion, Playlist, Resultados};

/// Algo que se puede escribir en una línea del monitor serial.
pub trait EnLinea {
    fn escribir(&self, salida: &mut impl Write) -> fmt::Result;
}

impl EnLinea for Cancion {
    fn escribir(&self, salida: &mut impl Write) -> fmt::Result {
        write!(salida, "{}", self.titulo)?;
        if !self.version.is_empty() {
            write!(salida, " ({})", self.version)?;
        }
        let (min, seg) = (self.segundos / 60, self.segundos % 60);
        write!(
            salida,
            " - {} [{min}:{seg:02}]  id {}",
            nombres(&self.artistas),
            self.id
        )
    }
}

impl EnLinea for Album {
    fn escribir(&self, salida: &mut impl Write) -> fmt::Result {
        write!(salida, "{} - {}", self.titulo, nombres(&self.artistas))?;
        if let Some(anio) = self.fecha.get(..4) {
            write!(salida, " ({anio})")?;
        }
        write!(salida, ", {} canciones  id {}", self.canciones, self.id)
    }
}

impl EnLinea for Artista {
    fn escribir(&self, salida: &mut impl Write) -> fmt::Result {
        write!(salida, "{}  id {}", self.nombre, self.id)
    }
}

impl EnLinea for Playlist {
    fn escribir(&self, salida: &mut impl Write) -> fmt::Result {
        write!(
            salida,
            "{}, {} canciones  id {}",
            self.titulo, self.canciones, self.uuid
        )
    }
}

/// Escribe los resultados de una búsqueda para leerlos en el monitor serial.
pub fn mostrar_resultados(r: &Resultados, salida: &mut impl Write) -> fmt::Result {
    if r.esta_vacio() {
        return writeln!(salida, "Sin resultados.");
    }
    seccion("CANCIONES", &r.canciones, salida)?;
    seccion("ÁLBUMES", &r.albumes, salida)?;
    seccion("ARTISTAS", &r.artistas, salida)?;
    seccion("PLAYLISTS", &r.playlists, salida)
}

fn seccion(titulo: &str, elementos: &[impl EnLinea], salida: &mut impl Write) -> fmt::Result {
    if !elementos.is_empty() {
        writeln!(salida, "\n{titulo}")?;
    }
    for e in elementos {
        salida.write_str("  ")?;
        e.escribir(salida)?;
        salida.write_char('\n')?;
    }
    Ok(())
}

/// Escribe una lista numerada. `primero` es el número del primer elemento.
pub fn mostrar_numerados(
    elementos: &[impl EnLinea],
    primero: usize,
    salida: &mut impl Write,
) -> fmt::Result {
    for (i, e) in elementos.iter().enumerate() {
        write!(salida, "{:>4}. ", primero + i)?;
        e.escribir(salida)?;
        salida.write_char('\n')?;
    }
    Ok(())
}

fn nombres(artistas: &[Artista]) -> String {
    let mut s = String::new();
    for a in artistas {
        if !s.is_empty() {
            s.push_str(", ");
        }
        s.push_str(&a.nombre);
    }
    s
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use alloc::vec;

    #[test]
    fn lista_numerada() {
        let p = |t: &str| Playlist {
            uuid: "u".into(),
            titulo: t.into(),
            canciones: 3,
        };
        let mut s = String::new();
        mostrar_numerados(&[p("Uno"), p("Dos")], 9, &mut s).unwrap();
        assert_eq!(
            s,
            "   9. Uno, 3 canciones  id u\n  10. Dos, 3 canciones  id u\n"
        );
    }

    #[test]
    fn formato_de_cancion() {
        let artista = |n: &str| Artista {
            id: 1,
            nombre: n.into(),
        };
        let r = Resultados {
            canciones: vec![Cancion {
                id: 7,
                titulo: "Tema".into(),
                version: "En vivo".into(),
                segundos: 185,
                artistas: vec![artista("Uno"), artista("Dos")],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut s = String::new();
        mostrar_resultados(&r, &mut s).unwrap();
        assert_eq!(s, "\nCANCIONES\n  Tema (En vivo) - Uno, Dos [3:05]  id 7\n");
    }
}
