use alloc::format;
use alloc::string::{String, ToString};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::http::{codificar_url, formulario};
use crate::modelos::{Envuelto, Lista, ResultadosCrudos};
use crate::{
    Album, Artista, Cancion, Error, Http, Metodo, Pagina, Peticion, Playlist, Respuesta, Resultados,
};

const URL_CODIGO: &str = "https://auth.tidal.com/v1/oauth2/device_authorization";
const URL_TOKEN: &str = "https://auth.tidal.com/v1/oauth2/token";
const URL_API: &str = "https://api.tidal.com/v1";
const PERMISOS: &str = "r_usr w_usr";
const AGENTE: &str = concat!("tidal-esp32/", env!("CARGO_PKG_VERSION"));

/// Identifican a la aplicación, no a la persona. La librería no trae ninguna:
/// las pone quien la usa.
#[derive(Clone, PartialEq, Eq)]
pub struct Credenciales {
    pub client_id: String,
    pub client_secret: String,
}

/// La sesión de TIDAL. Es como una contraseña: no hay que mostrarla ni subirla a git.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sesion {
    /// Se usa en cada petición. Caduca pronto y se renueva sola.
    pub token_acceso: String,
    /// Sirve para pedir otro `token_acceso` sin repetir el inicio de sesión.
    pub token_renovacion: String,
    /// País de la cuenta (por ejemplo `ES`). TIDAL lo pide en las búsquedas.
    pub pais: String,
    /// Número de usuario, para pedir su biblioteca. Falta en las sesiones que se
    /// guardaron con la versión 0.1: se le pregunta a TIDAL la primera vez.
    #[serde(default)]
    pub usuario: Option<u64>,
}

/// Lo que hay que mostrar a la persona para que apruebe el acceso.
#[derive(Clone)]
pub struct CodigoEnlace {
    /// Dirección completa, la que va dentro del QR.
    pub url: String,
    /// El código corto, por si se prefiere escribirlo a mano en link.tidal.com.
    pub codigo: String,
    /// Segundos que tarda en caducar.
    pub caduca_en: u32,
    /// Segundos que hay que esperar entre una consulta y la siguiente.
    pub intervalo: u32,
    codigo_interno: String,
}

/// Resultado de preguntar a TIDAL si ya se aprobó el código.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoLogin {
    /// Todavía no. Hay que volver a preguntar tras `intervalo` segundos.
    Pendiente,
    /// Todavía no, y además TIDAL pide preguntar con menos frecuencia.
    MasDespacio,
    /// ¡Listo! La sesión ya está dentro del [`Cliente`].
    Aprobado,
}

// Formas exactas de las respuestas de TIDAL.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CodigoCrudo {
    device_code: String,
    user_code: String,
    verification_uri_complete: String,
    expires_in: u32,
    #[serde(default = "intervalo_por_defecto")]
    interval: u32,
}

fn intervalo_por_defecto() -> u32 {
    5
}

#[derive(Deserialize)]
struct TokenCrudo {
    access_token: String,
    refresh_token: Option<String>,
    user: Option<UsuarioCrudo>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UsuarioCrudo {
    user_id: Option<u64>,
    country_code: Option<String>,
}

#[derive(Deserialize, Default)]
struct ErrorCrudo {
    // El servidor de sesiones usa `error`...
    error: Option<String>,
    error_description: Option<String>,
    // ...y el del catálogo usa `userMessage`.
    #[serde(rename = "userMessage")]
    user_message: Option<String>,
}

/// Cliente de TIDAL.
pub struct Cliente {
    credenciales: Credenciales,
    sesion: Option<Sesion>,
    sesion_cambiada: bool,
}

impl Cliente {
    /// `sesion` es la que se guardó en un uso anterior, o `None` la primera vez.
    pub fn nuevo(credenciales: Credenciales, sesion: Option<Sesion>) -> Self {
        Cliente {
            credenciales,
            sesion,
            sesion_cambiada: false,
        }
    }

    pub fn sesion(&self) -> Option<&Sesion> {
        self.sesion.as_ref()
    }

    /// Dice si la sesión cambió desde la última vez que se preguntó. En ese caso
    /// hay que volver a guardarla (o borrarla, si [`Cliente::sesion`] es `None`).
    pub fn sesion_cambiada(&mut self) -> bool {
        core::mem::take(&mut self.sesion_cambiada)
    }

    /// Paso 1 del inicio de sesión: pedir un código para link.tidal.com.
    pub fn pedir_codigo(&self, http: &mut impl Http) -> Result<CodigoEnlace, Error> {
        let cuerpo = formulario(&[
            ("client_id", &self.credenciales.client_id),
            ("scope", PERMISOS),
        ]);
        let r = publicar(http, URL_CODIGO, &cuerpo)?;
        if r.estado != 200 {
            return Err(error_de(&r));
        }
        let c: CodigoCrudo = leer_json(&r)?;
        // TIDAL manda la dirección sin el "https://" delante.
        let url = if c.verification_uri_complete.starts_with("http") {
            c.verification_uri_complete
        } else {
            format!("https://{}", c.verification_uri_complete)
        };
        Ok(CodigoEnlace {
            url,
            codigo: c.user_code,
            caduca_en: c.expires_in,
            intervalo: c.interval.max(1),
            codigo_interno: c.device_code,
        })
    }

    /// Paso 2: preguntar si ya se aprobó. Se repite hasta que diga `Aprobado`.
    pub fn consultar_codigo(
        &mut self,
        http: &mut impl Http,
        codigo: &CodigoEnlace,
    ) -> Result<EstadoLogin, Error> {
        let cuerpo = formulario(&[
            ("client_id", &self.credenciales.client_id),
            ("client_secret", &self.credenciales.client_secret),
            ("device_code", &codigo.codigo_interno),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("scope", PERMISOS),
        ]);
        let r = publicar(http, URL_TOKEN, &cuerpo)?;
        if r.estado == 200 {
            let t: TokenCrudo = leer_json(&r)?;
            let usuario = t.user.as_ref().and_then(|u| u.user_id);
            let (Some(token_renovacion), Some(pais)) =
                (t.refresh_token, t.user.and_then(|u| u.country_code))
            else {
                return Err(Error::RespuestaInvalida("faltan datos de la sesión".into()));
            };
            self.cambiar_sesion(Some(Sesion {
                token_acceso: t.access_token,
                token_renovacion,
                pais,
                usuario,
            }));
            return Ok(EstadoLogin::Aprobado);
        }
        match leer_error(&r).error.as_deref() {
            Some("authorization_pending") => Ok(EstadoLogin::Pendiente),
            Some("slow_down") => Ok(EstadoLogin::MasDespacio),
            Some("expired_token") => Err(Error::CodigoCaducado),
            Some("access_denied") => Err(Error::AccesoDenegado),
            _ => Err(error_de(&r)),
        }
    }

    /// Busca canciones, álbumes, artistas y playlists. `limite` es el máximo de
    /// resultados de cada tipo; conviene que sea pequeño para no llenar la memoria.
    pub fn buscar(
        &mut self,
        http: &mut impl Http,
        texto: &str,
        limite: u32,
    ) -> Result<Resultados, Error> {
        let pais = &self.sesion.as_ref().ok_or(Error::SinSesion)?.pais;
        let url = format!(
            "{URL_API}/search/top-hits?query={}&limit={limite}&offset=0\
             &types=ARTISTS,ALBUMS,TRACKS,PLAYLISTS&countryCode={}&locale=en_US&deviceType=BROWSER",
            codificar_url(texto),
            codificar_url(pais),
        );
        let crudos: ResultadosCrudos = self.obtener(http, &url)?;
        Ok(crudos.into())
    }

    /// Las playlists que creó la persona y las que guardó de otros.
    ///
    /// Como todas las listas, se pide por trozos: `limite` elementos a partir de
    /// la posición `desde` (la primera es la 0). TIDAL no da más de 50 playlists
    /// de una vez.
    pub fn mis_playlists(
        &mut self,
        http: &mut impl Http,
        desde: u32,
        limite: u32,
    ) -> Result<Pagina<Playlist>, Error> {
        self.biblioteca(http, "playlistsAndFavoritePlaylists?", desde, limite)
    }

    /// Las canciones marcadas como favoritas, primero las más recientes.
    pub fn canciones_favoritas(
        &mut self,
        http: &mut impl Http,
        desde: u32,
        limite: u32,
    ) -> Result<Pagina<Cancion>, Error> {
        self.biblioteca(
            http,
            "favorites/tracks?order=DATE&orderDirection=DESC&",
            desde,
            limite,
        )
    }

    /// Los álbumes favoritos, primero los más recientes.
    pub fn albumes_favoritos(
        &mut self,
        http: &mut impl Http,
        desde: u32,
        limite: u32,
    ) -> Result<Pagina<Album>, Error> {
        self.biblioteca(
            http,
            "favorites/albums?order=DATE&orderDirection=DESC&",
            desde,
            limite,
        )
    }

    /// Los artistas favoritos, primero los más recientes.
    pub fn artistas_favoritos(
        &mut self,
        http: &mut impl Http,
        desde: u32,
        limite: u32,
    ) -> Result<Pagina<Artista>, Error> {
        self.biblioteca(
            http,
            "favorites/artists?order=DATE&orderDirection=DESC&",
            desde,
            limite,
        )
    }

    /// Las canciones de una playlist, sea propia o de otra persona. No incluye
    /// los videos que pueda tener.
    pub fn canciones_de_playlist(
        &mut self,
        http: &mut impl Http,
        uuid: &str,
        desde: u32,
        limite: u32,
    ) -> Result<Pagina<Cancion>, Error> {
        let ruta = format!("playlists/{}/tracks?", codificar_url(uuid));
        let lista: Lista<Cancion> = self.obtener_trozo(http, &ruta, desde, limite)?;
        Ok(lista.en_pagina(desde, limite, Some))
    }

    /// Pide un trozo de algo que pertenece a la persona. En estas listas TIDAL
    /// mete cada elemento dentro de otro objeto, junto a la fecha en que se guardó.
    fn biblioteca<T: DeserializeOwned>(
        &mut self,
        http: &mut impl Http,
        que: &str,
        desde: u32,
        limite: u32,
    ) -> Result<Pagina<T>, Error> {
        let usuario = self.usuario(http)?;
        let ruta = format!("users/{usuario}/{que}");
        let lista: Lista<Envuelto<T>> = self.obtener_trozo(http, &ruta, desde, limite)?;
        Ok(lista.en_pagina(desde, limite, |e| e.item))
    }

    /// `ruta` tiene que acabar en `?` o en `&`.
    fn obtener_trozo<T: DeserializeOwned>(
        &mut self,
        http: &mut impl Http,
        ruta: &str,
        desde: u32,
        limite: u32,
    ) -> Result<T, Error> {
        let pais = &self.sesion.as_ref().ok_or(Error::SinSesion)?.pais;
        let url = format!(
            "{URL_API}/{ruta}limit={limite}&offset={desde}\
             &countryCode={}&locale=en_US&deviceType=BROWSER",
            codificar_url(pais),
        );
        self.obtener(http, &url)
    }

    /// El número de usuario. Si no se conoce, lo pregunta y lo deja en la sesión.
    fn usuario(&mut self, http: &mut impl Http) -> Result<u64, Error> {
        if let Some(usuario) = self.sesion.as_ref().ok_or(Error::SinSesion)?.usuario {
            return Ok(usuario);
        }
        let datos: UsuarioCrudo = self.obtener(http, &format!("{URL_API}/sessions"))?;
        let usuario = datos
            .user_id
            .ok_or_else(|| Error::RespuestaInvalida("falta el número de usuario".into()))?;
        // `obtener` pudo renovar la sesión: se completa la que haya ahora.
        let mut sesion = self.sesion.clone().ok_or(Error::SinSesion)?;
        sesion.usuario = Some(usuario);
        self.cambiar_sesion(Some(sesion));
        Ok(usuario)
    }

    /// Hace una petición con la sesión puesta. Si TIDAL dice que el token
    /// caducó (401), lo renueva y lo intenta una vez más.
    fn obtener<T: DeserializeOwned>(
        &mut self,
        http: &mut impl Http,
        url: &str,
    ) -> Result<T, Error> {
        let mut r = self.obtener_una_vez(http, url)?;
        if r.estado == 401 {
            self.renovar(http)?;
            r = self.obtener_una_vez(http, url)?;
        }
        if r.estado != 200 {
            return Err(error_de(&r));
        }
        leer_json(&r)
    }

    fn obtener_una_vez(&self, http: &mut impl Http, url: &str) -> Result<Respuesta, Error> {
        let sesion = self.sesion.as_ref().ok_or(Error::SinSesion)?;
        let autorizacion = format!("Bearer {}", sesion.token_acceso);
        http.enviar(&Peticion {
            metodo: Metodo::Get,
            url,
            cabeceras: &[
                ("Authorization", &autorizacion),
                ("Accept", "application/json"),
                ("User-Agent", AGENTE),
            ],
            cuerpo: "",
        })
        .map_err(Error::Red)
    }

    fn renovar(&mut self, http: &mut impl Http) -> Result<(), Error> {
        let anterior = self.sesion.clone().ok_or(Error::SinSesion)?;
        let cuerpo = formulario(&[
            ("client_id", &self.credenciales.client_id),
            ("client_secret", &self.credenciales.client_secret),
            ("refresh_token", &anterior.token_renovacion),
            ("grant_type", "refresh_token"),
        ]);
        let r = publicar(http, URL_TOKEN, &cuerpo)?;
        if r.estado == 200 {
            let t: TokenCrudo = leer_json(&r)?;
            self.cambiar_sesion(Some(Sesion {
                token_acceso: t.access_token,
                // Al renovar, TIDAL puede no repetir estos datos: valen los de antes.
                token_renovacion: t.refresh_token.unwrap_or(anterior.token_renovacion),
                pais: t.user.and_then(|u| u.country_code).unwrap_or(anterior.pais),
                usuario: anterior.usuario,
            }));
            return Ok(());
        }
        // Solo se olvida la sesión si TIDAL dice claramente que ya no vale. Un
        // fallo pasajero del servidor no debe obligar a iniciar sesión otra vez.
        if leer_error(&r).error.as_deref() == Some("invalid_grant") {
            self.cambiar_sesion(None);
            return Err(Error::SesionCaducada);
        }
        Err(error_de(&r))
    }

    fn cambiar_sesion(&mut self, sesion: Option<Sesion>) {
        self.sesion = sesion;
        self.sesion_cambiada = true;
    }
}

fn publicar(http: &mut impl Http, url: &str, cuerpo: &str) -> Result<Respuesta, Error> {
    http.enviar(&Peticion {
        metodo: Metodo::Post,
        url,
        cabeceras: &[
            ("Content-Type", "application/x-www-form-urlencoded"),
            ("Accept", "application/json"),
            ("User-Agent", AGENTE),
        ],
        cuerpo,
    })
    .map_err(Error::Red)
}

fn leer_json<T: DeserializeOwned>(r: &Respuesta) -> Result<T, Error> {
    serde_json::from_slice(&r.cuerpo).map_err(|e| Error::RespuestaInvalida(e.to_string()))
}

fn leer_error(r: &Respuesta) -> ErrorCrudo {
    serde_json::from_slice(&r.cuerpo).unwrap_or_default()
}

fn error_de(r: &Respuesta) -> Error {
    if r.estado == 429 {
        return Error::DemasiadasPeticiones;
    }
    let e = leer_error(r);
    if matches!(
        e.error.as_deref(),
        Some("invalid_client" | "unauthorized_client")
    ) {
        return Error::CredencialesInvalidas;
    }
    Error::Api {
        estado: r.estado,
        mensaje: e
            .error_description
            .or(e.user_message)
            .or(e.error)
            .unwrap_or_else(|| "sin más detalles".to_string()),
    }
}
