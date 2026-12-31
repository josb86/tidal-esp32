use alloc::string::String;
use core::fmt::{self, Write};
use tidal_core::{Artista, Resultados};

/// Escribe los resultados de una búsqueda para leerlos en el monitor serial.
pub fn mostrar_resultados(r: &Resultados, salida: &mut impl Write) -> fmt::Result {
    if r.esta_vacio() {
        return writeln!(salida, "Sin resultados.");
    }
    if !r.canciones.is_empty() {
        writeln!(salida, "\nCANCIONES")?;
    }
    for c in &r.canciones {
        write!(salida, "  {}", c.titulo)?;
        if !c.version.is_empty() {
            write!(salida, " ({})", c.version)?;
        }
        let (min, seg) = (c.segundos / 60, c.segundos % 60);
        writeln!(
            salida,
            " - {} [{min}:{seg:02}]  id {}",
            nombres(&c.artistas),
            c.id
        )?;
    }
    if !r.albumes.is_empty() {
        writeln!(salida, "\nÁLBUMES")?;
    }
    for a in &r.albumes {
        write!(salida, "  {} - {}", a.titulo, nombres(&a.artistas))?;
        if let Some(anio) = a.fecha.get(..4) {
            write!(salida, " ({anio})")?;
        }
        writeln!(salida, ", {} canciones  id {}", a.canciones, a.id)?;
    }
    if !r.artistas.is_empty() {
        writeln!(salida, "\nARTISTAS")?;
    }
    for a in &r.artistas {
        writeln!(salida, "  {}  id {}", a.nombre, a.id)?;
    }
    if !r.playlists.is_empty() {
        writeln!(salida, "\nPLAYLISTS")?;
    }
    for p in &r.playlists {
        writeln!(
            salida,
            "  {}, {} canciones  id {}",
            p.titulo, p.canciones, p.uuid
        )?;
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
    use tidal_core::Cancion;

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
