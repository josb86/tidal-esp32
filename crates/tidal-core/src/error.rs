use alloc::string::String;
use core::fmt;

/// Todo lo que puede salir mal al hablar con TIDAL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// No se pudo completar la petición (sin WiFi, tiempo agotado, TLS...).
    Red(String),
    /// TIDAL respondió algo que no se pudo entender.
    RespuestaInvalida(String),
    /// Hace falta iniciar sesión primero.
    SinSesion,
    /// La sesión guardada ya no vale: hay que volver a iniciar sesión.
    SesionCaducada,
    /// El código de link.tidal.com caducó antes de aprobarlo.
    CodigoCaducado,
    /// Se rechazó el acceso en link.tidal.com.
    AccesoDenegado,
    /// TIDAL no acepta el client_id o el client_secret.
    CredencialesInvalidas,
    /// Demasiadas peticiones seguidas: hay que esperar.
    DemasiadasPeticiones,
    /// Cualquier otro error que devuelva TIDAL.
    Api { estado: u16, mensaje: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Red(m) => write!(f, "fallo de red: {m}"),
            Error::RespuestaInvalida(m) => write!(f, "respuesta de TIDAL no reconocida: {m}"),
            Error::SinSesion => f.write_str("no hay sesión iniciada"),
            Error::SesionCaducada => f.write_str("la sesión caducó, hay que iniciarla otra vez"),
            Error::CodigoCaducado => f.write_str("el código caducó sin aprobarse"),
            Error::AccesoDenegado => f.write_str("se rechazó el acceso"),
            Error::CredencialesInvalidas => {
                f.write_str("TIDAL no acepta el client_id o el client_secret")
            }
            Error::DemasiadasPeticiones => {
                f.write_str("demasiadas peticiones seguidas, espera unos minutos")
            }
            Error::Api { estado, mensaje } => write!(f, "TIDAL respondió {estado}: {mensaje}"),
        }
    }
}

impl core::error::Error for Error {}
