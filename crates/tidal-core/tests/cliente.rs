//! Pruebas con un TIDAL de mentira: no usan internet ni cuentas reales.

use std::collections::VecDeque;
use tidal_core::*;

/// Devuelve respuestas preparadas y apunta lo que se le pidió.
#[derive(Default)]
struct TidalFalso {
    respuestas: VecDeque<Result<(u16, &'static str), &'static str>>,
    pedidos: Vec<(Metodo, String, String, String)>, // método, url, autorización, cuerpo
}

impl TidalFalso {
    fn con(respuestas: &[(u16, &'static str)]) -> Self {
        TidalFalso {
            respuestas: respuestas.iter().map(|r| Ok(*r)).collect(),
            pedidos: vec![],
        }
    }
}

impl Http for TidalFalso {
    fn enviar(&mut self, p: &Peticion<'_>) -> Result<Respuesta, String> {
        let aut = p.cabeceras.iter().find(|c| c.0 == "Authorization");
        self.pedidos.push((
            p.metodo,
            p.url.into(),
            aut.map(|c| c.1.to_string()).unwrap_or_default(),
            p.cuerpo.into(),
        ));
        match self.respuestas.pop_front().expect("petición inesperada") {
            Ok((estado, cuerpo)) => Ok(Respuesta {
                estado,
                cuerpo: cuerpo.into(),
            }),
            Err(e) => Err(e.into()),
        }
    }
}

const CODIGO: &str = r#"{"deviceCode":"interno-1","userCode":"ABCDE","verificationUri":"link.tidal.com",
    "verificationUriComplete":"link.tidal.com/ABCDE","expiresIn":300,"interval":2}"#;
const TOKEN: &str = r#"{"access_token":"acceso-1","refresh_token":"renueva-1","token_type":"Bearer",
    "expires_in":14400,"user":{"userId":1,"countryCode":"ES"}}"#;
const RENOVADO: &str = r#"{"access_token":"acceso-2","token_type":"Bearer","expires_in":14400}"#;
const CADUCADO: &str = r#"{"status":401,"subStatus":11003,"userMessage":"The token has expired."}"#;
const VACIO: &str = "{}";
const BUSQUEDA: &str = r#"{
  "artists":{"limit":5,"items":[{"id":10,"name":"Grupo Ñ","picture":null}]},
  "albums":{"items":[{"id":20,"title":"Disco","artists":[{"id":10,"name":"Grupo Ñ"}],
     "releaseDate":"2001-02-03","numberOfTracks":12}]},
  "tracks":{"items":[{"id":30,"title":"Canción","version":null,"duration":245,
     "artists":[{"id":10,"name":"Grupo Ñ"}],"album":{"id":20,"title":"Disco","releaseDate":null}}]},
  "playlists":{"items":[{"uuid":"u-1","title":"Mezcla","numberOfTracks":40}]},
  "videos":{"items":[{"id":1}]},"topHit":null}"#;

fn credenciales() -> Credenciales {
    Credenciales {
        client_id: "id".into(),
        client_secret: "se+creto=".into(),
    }
}

fn con_sesion() -> Cliente {
    let sesion = Sesion {
        token_acceso: "acceso-1".into(),
        token_renovacion: "renueva-1".into(),
        pais: "ES".into(),
        usuario: Some(77),
    };
    Cliente::nuevo(credenciales(), Some(sesion))
}

#[test]
fn login_completo_con_codigo() {
    let mut tidal = TidalFalso::con(&[
        (200, CODIGO),
        (
            400,
            r#"{"status":400,"error":"authorization_pending","sub_status":1002}"#,
        ),
        (400, r#"{"error":"slow_down"}"#),
        (200, TOKEN),
    ]);
    let mut c = Cliente::nuevo(credenciales(), None);
    let codigo = c.pedir_codigo(&mut tidal).unwrap();
    assert_eq!(codigo.url, "https://link.tidal.com/ABCDE");
    assert_eq!(
        (codigo.codigo.as_str(), codigo.caduca_en, codigo.intervalo),
        ("ABCDE", 300, 2)
    );

    assert_eq!(
        c.consultar_codigo(&mut tidal, &codigo),
        Ok(EstadoLogin::Pendiente)
    );
    assert_eq!(
        c.consultar_codigo(&mut tidal, &codigo),
        Ok(EstadoLogin::MasDespacio)
    );
    assert!(!c.sesion_cambiada());
    assert_eq!(
        c.consultar_codigo(&mut tidal, &codigo),
        Ok(EstadoLogin::Aprobado)
    );
    assert!(c.sesion_cambiada());
    assert!(!c.sesion_cambiada());
    let s = c.sesion().unwrap();
    assert_eq!(
        (s.token_acceso.as_str(), s.pais.as_str(), s.usuario),
        ("acceso-1", "ES", Some(1))
    );

    assert_eq!(tidal.pedidos[0].3, "client_id=id&scope=r_usr%20w_usr");
    let cuerpo = &tidal.pedidos[1].3;
    assert!(cuerpo.contains("client_secret=se%2Bcreto%3D&device_code=interno-1"));
}

#[test]
fn errores_del_login() {
    let casos = [
        (400, r#"{"error":"expired_token"}"#, Error::CodigoCaducado),
        (400, r#"{"error":"access_denied"}"#, Error::AccesoDenegado),
        (
            401,
            r#"{"error":"invalid_client"}"#,
            Error::CredencialesInvalidas,
        ),
        (429, "", Error::DemasiadasPeticiones),
    ];
    for (estado, cuerpo, esperado) in casos {
        let mut tidal = TidalFalso::con(&[(200, CODIGO), (estado, cuerpo)]);
        let mut c = Cliente::nuevo(credenciales(), None);
        let codigo = c.pedir_codigo(&mut tidal).unwrap();
        assert_eq!(c.consultar_codigo(&mut tidal, &codigo), Err(esperado));
        assert!(c.sesion().is_none());
    }
}

#[test]
fn busqueda() {
    let mut tidal = TidalFalso::con(&[(200, BUSQUEDA)]);
    let r = con_sesion().buscar(&mut tidal, "café & té", 5).unwrap();
    assert_eq!(r.canciones[0].titulo, "Canción");
    assert_eq!(r.canciones[0].version, "");
    assert_eq!(r.canciones[0].segundos, 245);
    assert_eq!(r.canciones[0].album.titulo, "Disco");
    assert_eq!(r.albumes[0].fecha, "2001-02-03");
    assert_eq!(r.artistas[0].nombre, "Grupo Ñ");
    assert_eq!(r.playlists[0].uuid, "u-1");

    let (metodo, url, autorizacion, _) = &tidal.pedidos[0];
    assert_eq!(*metodo, Metodo::Get);
    assert!(url.starts_with(
        "https://api.tidal.com/v1/search/top-hits?query=caf%C3%A9%20%26%20t%C3%A9&limit=5"
    ));
    assert!(url.contains("&countryCode=ES&"));
    assert_eq!(autorizacion, "Bearer acceso-1");
}

#[test]
fn renueva_la_sesion_y_repite() {
    let mut tidal = TidalFalso::con(&[(401, CADUCADO), (200, RENOVADO), (200, VACIO)]);
    let mut c = con_sesion();
    assert!(c.buscar(&mut tidal, "x", 5).unwrap().esta_vacio());
    assert_eq!(tidal.pedidos[2].2, "Bearer acceso-2");
    assert!(c.sesion_cambiada());
    // Lo que TIDAL no repite al renovar se conserva.
    let s = c.sesion().unwrap();
    assert_eq!(
        (s.token_renovacion.as_str(), s.pais.as_str(), s.usuario),
        ("renueva-1", "ES", Some(77))
    );
}

#[test]
fn no_entra_en_bucle_si_sigue_el_401() {
    let mut tidal = TidalFalso::con(&[(401, CADUCADO), (200, RENOVADO), (401, CADUCADO)]);
    let e = con_sesion().buscar(&mut tidal, "x", 5).unwrap_err();
    assert!(matches!(e, Error::Api { estado: 401, .. }));
    assert_eq!(tidal.pedidos.len(), 3);
}

#[test]
fn sesion_rechazada_se_olvida() {
    let mut tidal = TidalFalso::con(&[(401, CADUCADO), (400, r#"{"error":"invalid_grant"}"#)]);
    let mut c = con_sesion();
    assert_eq!(c.buscar(&mut tidal, "x", 5), Err(Error::SesionCaducada));
    assert!(c.sesion_cambiada() && c.sesion().is_none());
}

#[test]
fn fallo_pasajero_conserva_la_sesion() {
    let mut tidal = TidalFalso::con(&[(401, CADUCADO), (503, "<html>")]);
    let mut c = con_sesion();
    assert!(matches!(
        c.buscar(&mut tidal, "x", 5),
        Err(Error::Api { estado: 503, .. })
    ));
    assert!(!c.sesion_cambiada() && c.sesion().is_some());

    let mut tidal = TidalFalso::default();
    tidal.respuestas.push_back(Err("sin WiFi"));
    assert_eq!(
        c.buscar(&mut tidal, "x", 5),
        Err(Error::Red("sin WiFi".into()))
    );
}

#[test]
fn sin_sesion_no_llama_a_tidal() {
    let mut tidal = TidalFalso::default();
    let e = Cliente::nuevo(credenciales(), None).buscar(&mut tidal, "x", 5);
    assert_eq!(e, Err(Error::SinSesion));
    assert!(tidal.pedidos.is_empty());
}

#[test]
fn mis_playlists_por_trozos() {
    let mut tidal = TidalFalso::con(&[(
        200,
        r#"{"limit":2,"offset":2,"totalNumberOfItems":5,"items":[
            {"type":"USER_CREATED","created":"2024-01-01","playlist":
                {"uuid":"u-1","title":"Mía","numberOfTracks":3,"creator":{"id":77}}},
            {"type":"USER_FAVORITE","created":"2024-01-01","playlist":null}]}"#,
    )]);
    let p = con_sesion().mis_playlists(&mut tidal, 2, 2).unwrap();
    assert_eq!(p.elementos.len(), 1);
    assert_eq!(p.elementos[0].titulo, "Mía");
    assert_eq!((p.total, p.siguiente), (5, Some(4)));
    assert_eq!(
        tidal.pedidos[0].1,
        "https://api.tidal.com/v1/users/77/playlistsAndFavoritePlaylists\
         ?limit=2&offset=2&countryCode=ES&locale=en_US&deviceType=BROWSER"
    );
}

#[test]
fn favoritos() {
    let mut tidal = TidalFalso::con(&[
        (
            200,
            r#"{"totalNumberOfItems":1,"items":[{"created":"2024","item":
                {"id":30,"title":"Canción","duration":245,"artists":[{"id":10,"name":"Grupo Ñ"}]}}]}"#,
        ),
        (
            200,
            r#"{"totalNumberOfItems":1,"items":[{"item":{"id":20,"title":"Disco"}}]}"#,
        ),
        (200, r#"{"totalNumberOfItems":0,"items":[]}"#),
    ]);
    let mut c = con_sesion();
    let canciones = c.canciones_favoritas(&mut tidal, 0, 20).unwrap();
    assert_eq!(canciones.elementos[0].artistas[0].nombre, "Grupo Ñ");
    assert_eq!(canciones.siguiente, None);
    let albumes = c.albumes_favoritos(&mut tidal, 0, 20).unwrap();
    assert_eq!(albumes.elementos[0].titulo, "Disco");
    let artistas = c.artistas_favoritos(&mut tidal, 0, 20).unwrap();
    assert!(artistas.elementos.is_empty());
    for (pedido, que) in tidal.pedidos.iter().zip(["tracks", "albums", "artists"]) {
        assert!(pedido.1.starts_with(&format!(
            "https://api.tidal.com/v1/users/77/favorites/{que}\
             ?order=DATE&orderDirection=DESC&limit=20&offset=0&"
        )));
    }
}

#[test]
fn canciones_de_una_playlist() {
    let mut tidal = TidalFalso::con(&[
        (
            200,
            r#"{"totalNumberOfItems":9,"items":[{"id":30,"title":"Canción"}]}"#,
        ),
        // El total no cuadra: un trozo vacío es el final.
        (200, r#"{"totalNumberOfItems":9,"items":[]}"#),
        (404, r#"{"status":404,"userMessage":"Playlist not found"}"#),
    ]);
    let mut c = con_sesion();
    let p = c.canciones_de_playlist(&mut tidal, "a-1", 0, 2).unwrap();
    assert_eq!(p.elementos[0].id, 30);
    assert_eq!(p.siguiente, Some(2));
    assert!(tidal.pedidos[0]
        .1
        .starts_with("https://api.tidal.com/v1/playlists/a-1/tracks?limit=2&offset=0&"));
    let p = c.canciones_de_playlist(&mut tidal, "a-1", 2, 2).unwrap();
    assert_eq!(p.siguiente, None);
    // Lo que escribe la persona no puede cambiar la dirección a la que se llama.
    let e = c.canciones_de_playlist(&mut tidal, "../x?y", 0, 2);
    assert!(matches!(e, Err(Error::Api { estado: 404, .. })));
    assert!(tidal.pedidos[2].1.contains("/playlists/..%2Fx%3Fy/tracks?"));
}

/// Las sesiones de la versión 0.1 no guardaban el número de usuario: deben
/// seguir valiendo, sin repetir el inicio de sesión.
#[test]
fn sesion_antigua_averigua_el_usuario_una_vez() {
    let antigua = r#"{"token_acceso":"acceso-1","token_renovacion":"renueva-1","pais":"ES"}"#;
    let sesion: Sesion = serde_json::from_str(antigua).unwrap();
    let mut c = Cliente::nuevo(credenciales(), Some(sesion));
    let mut tidal = TidalFalso::con(&[
        (401, CADUCADO),
        (200, RENOVADO),
        (200, r#"{"sessionId":"s","userId":88,"countryCode":"ES"}"#),
        (200, VACIO),
        (200, VACIO),
    ]);
    c.mis_playlists(&mut tidal, 0, 20).unwrap();
    assert!(c.sesion_cambiada());
    c.mis_playlists(&mut tidal, 0, 20).unwrap();
    assert!(!c.sesion_cambiada());
    assert_eq!(tidal.pedidos.len(), 5);
    assert_eq!(tidal.pedidos[2].1, "https://api.tidal.com/v1/sessions");
    assert!(tidal.pedidos[4].1.contains("/users/88/"));
    let s = c.sesion().unwrap();
    assert_eq!((s.token_acceso.as_str(), s.usuario), ("acceso-2", Some(88)));
}
