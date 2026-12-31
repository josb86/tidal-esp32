/// Las órdenes que entiende el monitor serial.
#[derive(Debug, PartialEq, Eq)]
pub enum Orden<'a> {
    Vacia,
    Ayuda,
    Estado,
    Redes,
    Wifi,
    Claves,
    Login,
    Buscar(&'a str),
    Playlists,
    /// Ver las canciones de una playlist: su número en la lista, o su id.
    Lista(&'a str),
    Favoritos(Favoritos),
    /// Seguir viendo la última lista.
    Mas,
    Salir,
    BorrarTodo,
    Desconocida(&'a str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Favoritos {
    Canciones,
    Albumes,
    Artistas,
}

impl Favoritos {
    fn leer(nombre: &str) -> Option<Self> {
        let es = |n: &str| nombre.eq_ignore_ascii_case(n);
        match () {
            _ if es("") || es("canciones") => Some(Favoritos::Canciones),
            _ if es("albumes") || es("álbumes") => Some(Favoritos::Albumes),
            _ if es("artistas") => Some(Favoritos::Artistas),
            _ => None,
        }
    }
}

impl<'a> Orden<'a> {
    pub fn leer(linea: &'a str) -> Self {
        let linea = linea.trim();
        let (nombre, resto) = linea.split_once(char::is_whitespace).unwrap_or((linea, ""));
        // No importa si se escribe en mayúsculas.
        let es = |n: &str| nombre.eq_ignore_ascii_case(n);
        match () {
            _ if linea.is_empty() => Orden::Vacia,
            _ if es("buscar") => Orden::Buscar(resto.trim()),
            _ if es("lista") || es("playlist") => Orden::Lista(resto.trim()),
            _ if es("favoritos") => match Favoritos::leer(resto.trim()) {
                Some(f) => Orden::Favoritos(f),
                None => Orden::Desconocida(linea),
            },
            _ if !resto.is_empty() => Orden::Desconocida(linea),
            _ if es("ayuda") || es("help") || es("?") => Orden::Ayuda,
            _ if es("estado") => Orden::Estado,
            _ if es("redes") => Orden::Redes,
            _ if es("wifi") => Orden::Wifi,
            _ if es("claves") => Orden::Claves,
            _ if es("login") => Orden::Login,
            _ if es("playlists") => Orden::Playlists,
            _ if es("mas") || es("más") => Orden::Mas,
            _ if es("salir") => Orden::Salir,
            _ if es("borrar") => Orden::BorrarTodo,
            _ => Orden::Desconocida(linea),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_ordenes() {
        assert_eq!(
            Orden::leer("  Buscar  soda stereo "),
            Orden::Buscar("soda stereo")
        );
        assert_eq!(Orden::leer("buscar"), Orden::Buscar(""));
        assert_eq!(Orden::leer("lista  3"), Orden::Lista("3"));
        assert_eq!(Orden::leer("más"), Orden::Mas);
        assert_eq!(
            Orden::leer("favoritos"),
            Orden::Favoritos(Favoritos::Canciones)
        );
        assert_eq!(
            Orden::leer("Favoritos  álbumes"),
            Orden::Favoritos(Favoritos::Albumes)
        );
        assert_eq!(
            Orden::leer("favoritos videos"),
            Orden::Desconocida("favoritos videos")
        );
        assert_eq!(Orden::leer("LOGIN"), Orden::Login);
        assert_eq!(Orden::leer(""), Orden::Vacia);
        assert_eq!(
            Orden::leer("borrar algo"),
            Orden::Desconocida("borrar algo")
        );
    }
}
