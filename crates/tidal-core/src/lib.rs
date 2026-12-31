//! Lógica de TIDAL: inicio de sesión con código, búsqueda y biblioteca.
//!
//! Este paquete no sabe nada de WiFi, USB ni ESP32. Cuando necesita hablar con
//! internet, se lo pide a quien lo usa a través del trait [`Http`]. Así la misma
//! lógica sirve para el firmware en Rust, para las pruebas en el PC y, más
//! adelante, para una librería de Arduino.
//!
//! `no_std` significa que no usa la librería estándar de Rust (archivos, hilos,
//! red...), que no existe en todas las placas. `alloc` sí permite `String` y `Vec`.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod cliente;
mod error;
mod http;
mod modelos;

pub use cliente::{Cliente, CodigoEnlace, Credenciales, EstadoLogin, Sesion};
pub use error::Error;
pub use http::{codificar_url, Http, Metodo, Peticion, Respuesta};
pub use modelos::{Album, Artista, Cancion, Pagina, Playlist, Resultados};
