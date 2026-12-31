//! Los datos que devuelven la búsqueda y la biblioteca.
//!
//! TIDAL envía muchos más campos. Aquí solo están los que se usan: el resto se
//! descarta al leer la respuesta y no ocupa memoria en la placa.

use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Deserializer};

/// TIDAL a veces manda `null` donde se espera un valor. Lo tratamos como vacío.
fn nulo_es_vacio<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artista {
    #[serde(default)]
    pub id: u64,
    #[serde(rename = "name", default, deserialize_with = "nulo_es_vacio")]
    pub nombre: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Album {
    #[serde(default)]
    pub id: u64,
    #[serde(rename = "title", default, deserialize_with = "nulo_es_vacio")]
    pub titulo: String,
    #[serde(rename = "artists", default, deserialize_with = "nulo_es_vacio")]
    pub artistas: Vec<Artista>,
    /// Con el formato `2018-05-25`.
    #[serde(rename = "releaseDate", default, deserialize_with = "nulo_es_vacio")]
    pub fecha: String,
    #[serde(rename = "numberOfTracks", default, deserialize_with = "nulo_es_vacio")]
    pub canciones: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Cancion {
    #[serde(default)]
    pub id: u64,
    #[serde(rename = "title", default, deserialize_with = "nulo_es_vacio")]
    pub titulo: String,
    /// Por ejemplo `Remastered 2011`. Vacío si no hay.
    #[serde(default, deserialize_with = "nulo_es_vacio")]
    pub version: String,
    /// Duración en segundos.
    #[serde(rename = "duration", default, deserialize_with = "nulo_es_vacio")]
    pub segundos: u32,
    #[serde(rename = "artists", default, deserialize_with = "nulo_es_vacio")]
    pub artistas: Vec<Artista>,
    #[serde(default, deserialize_with = "nulo_es_vacio")]
    pub album: Album,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Playlist {
    #[serde(default, deserialize_with = "nulo_es_vacio")]
    pub uuid: String,
    #[serde(rename = "title", default, deserialize_with = "nulo_es_vacio")]
    pub titulo: String,
    #[serde(rename = "numberOfTracks", default, deserialize_with = "nulo_es_vacio")]
    pub canciones: u32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resultados {
    pub canciones: Vec<Cancion>,
    pub albumes: Vec<Album>,
    pub artistas: Vec<Artista>,
    pub playlists: Vec<Playlist>,
}

impl Resultados {
    pub fn esta_vacio(&self) -> bool {
        self.canciones.is_empty()
            && self.albumes.is_empty()
            && self.artistas.is_empty()
            && self.playlists.is_empty()
    }
}

/// Un trozo de una lista que puede ser muy larga.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pagina<T> {
    pub elementos: Vec<T>,
    /// Cuántos elementos hay en total, no solo en este trozo.
    pub total: u32,
    /// Posición desde la que hay que pedir el trozo siguiente, o `None` si este
    /// es el último.
    pub siguiente: Option<u32>,
}

// TIDAL envuelve cada lista en un objeto {"items": [...], "totalNumberOfItems": N}.
#[derive(Deserialize)]
#[serde(bound = "T: Deserialize<'de>")]
pub(crate) struct Lista<T> {
    #[serde(default = "Vec::new", deserialize_with = "nulo_es_vacio")]
    items: Vec<T>,
    #[serde(
        rename = "totalNumberOfItems",
        default,
        deserialize_with = "nulo_es_vacio"
    )]
    total: u32,
}

impl<T> Lista<T> {
    /// `sacar` obtiene el elemento de lo que mandó TIDAL, o `None` para saltarlo.
    pub(crate) fn en_pagina<U>(
        self,
        desde: u32,
        limite: u32,
        sacar: impl FnMut(T) -> Option<U>,
    ) -> Pagina<U> {
        // Se avanza lo pedido y no lo recibido, porque TIDAL puede quitar del
        // trozo lo que no está disponible. Un trozo vacío siempre es el último:
        // así no se pide para siempre si el total no cuadra.
        let fin = desde.saturating_add(limite);
        let siguiente = (!self.items.is_empty() && fin < self.total).then_some(fin);
        Pagina {
            total: self.total,
            siguiente,
            elementos: self.items.into_iter().filter_map(sacar).collect(),
        }
    }
}

/// Un elemento guardado en la biblioteca: `{"created": "...", "item": {...}}`.
/// En las playlists, el campo se llama `playlist` en vez de `item`.
#[derive(Deserialize)]
#[serde(bound = "T: Deserialize<'de>")]
pub(crate) struct Envuelto<T> {
    #[serde(alias = "playlist", default = "Option::default")]
    pub(crate) item: Option<T>,
}

impl<T> Default for Lista<T> {
    fn default() -> Self {
        Lista {
            items: Vec::new(),
            total: 0,
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct ResultadosCrudos {
    #[serde(default, deserialize_with = "nulo_es_vacio")]
    tracks: Lista<Cancion>,
    #[serde(default, deserialize_with = "nulo_es_vacio")]
    albums: Lista<Album>,
    #[serde(default, deserialize_with = "nulo_es_vacio")]
    artists: Lista<Artista>,
    #[serde(default, deserialize_with = "nulo_es_vacio")]
    playlists: Lista<Playlist>,
}

impl From<ResultadosCrudos> for Resultados {
    fn from(r: ResultadosCrudos) -> Self {
        Resultados {
            canciones: r.tracks.items,
            albumes: r.albums.items,
            artistas: r.artists.items,
            playlists: r.playlists.items,
        }
    }
}
