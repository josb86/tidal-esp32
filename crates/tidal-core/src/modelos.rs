//! Los datos que devuelve la búsqueda.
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

// TIDAL envuelve cada lista en un objeto {"items": [...], "totalNumberOfItems": N}.
#[derive(Deserialize)]
#[serde(bound = "T: Deserialize<'de>")]
struct Lista<T> {
    #[serde(default = "Vec::new", deserialize_with = "nulo_es_vacio")]
    items: Vec<T>,
}

impl<T> Default for Lista<T> {
    fn default() -> Self {
        Lista { items: Vec::new() }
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
