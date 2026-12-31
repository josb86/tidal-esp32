//! Peticiones HTTPS: la pieza que `tidal-core` necesita de la placa.

use std::time::Duration;

use embedded_svc::http::Method;
use esp_idf_svc::http::client::{Configuration, EspHttpConnection, FollowRedirectsPolicy};
use esp_idf_svc::sys::{self, EspError};
use tidal_core::{Http, Metodo, Peticion, Respuesta};

/// Tope de seguridad para no quedarse sin memoria con una respuesta enorme.
const TAMANO_MAXIMO: usize = 512 * 1024;

pub struct RedEsp;

impl Http for RedEsp {
    fn enviar(&mut self, peticion: &Peticion<'_>) -> Result<Respuesta, String> {
        enviar(peticion).map_err(|e| e.to_string())?
    }
}

fn enviar(p: &Peticion<'_>) -> Result<Result<Respuesta, String>, EspError> {
    let mut conexion = EspHttpConnection::new(&Configuration {
        timeout: Some(Duration::from_secs(20)),
        buffer_size: Some(4096),
        // La cabecera Authorization puede ser larga y tiene que caber entera.
        buffer_size_tx: Some(8192),
        // Comprueba que el servidor es de verdad TIDAL.
        crt_bundle_attach: Some(sys::esp_crt_bundle_attach),
        // La sesión no debe acabar en otra dirección por una redirección.
        follow_redirects_policy: FollowRedirectsPolicy::FollowNone,
        ..Default::default()
    })?;

    let largo = p.cuerpo.len().to_string();
    let mut cabeceras = p.cabeceras.to_vec();
    let metodo = match p.metodo {
        Metodo::Get => Method::Get,
        Metodo::Post => {
            cabeceras.push(("Content-Length", &largo));
            Method::Post
        }
    };
    conexion.initiate_request(metodo, p.url, &cabeceras)?;
    conexion.write_all(p.cuerpo.as_bytes())?;
    conexion.initiate_response()?;

    let estado = conexion.status();
    let mut cuerpo = Vec::new();
    let mut trozo = [0u8; 2048];
    loop {
        let n = conexion.read(&mut trozo)?;
        if n == 0 {
            break;
        }
        if cuerpo.len() + n > TAMANO_MAXIMO {
            return Ok(Err("la respuesta es demasiado grande".into()));
        }
        cuerpo.extend_from_slice(&trozo[..n]);
    }
    Ok(Ok(Respuesta { estado, cuerpo }))
}
