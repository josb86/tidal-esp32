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
    Salir,
    BorrarTodo,
    Desconocida(&'a str),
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
            _ if !resto.is_empty() => Orden::Desconocida(linea),
            _ if es("ayuda") || es("help") || es("?") => Orden::Ayuda,
            _ if es("estado") => Orden::Estado,
            _ if es("redes") => Orden::Redes,
            _ if es("wifi") => Orden::Wifi,
            _ if es("claves") => Orden::Claves,
            _ if es("login") => Orden::Login,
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
        assert_eq!(Orden::leer("LOGIN"), Orden::Login);
        assert_eq!(Orden::leer(""), Orden::Vacia);
        assert_eq!(
            Orden::leer("borrar algo"),
            Orden::Desconocida("borrar algo")
        );
    }
}
