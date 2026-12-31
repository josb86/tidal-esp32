//! Datos que sobreviven al apagar la placa. Se guardan en la zona "nvs" de la
//! memoria flash.
//!
//! OJO: no están cifrados. Quien tenga la placa en la mano podría leerlos, así
//! que antes de prestarla o venderla hay que usar la orden `borrar`.

use anyhow::Result;
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs, NvsDefault};
use tidal_core::{Credenciales, Sesion};

pub struct Almacen {
    nvs: EspNvs<NvsDefault>,
}

// Los nombres no pueden pasar de 15 letras.
const RED: &str = "wifi_red";
const CLAVE: &str = "wifi_clave";
const CLIENT_ID: &str = "client_id";
const CLIENT_SECRET: &str = "client_secret";
const SESION: &str = "sesion";
const FONDO_OSCURO: &str = "fondo_oscuro";

impl Almacen {
    pub fn nuevo(particion: EspDefaultNvsPartition) -> Result<Self> {
        Ok(Almacen {
            nvs: EspNvs::new(particion, "tidal", true)?,
        })
    }

    pub fn wifi(&self) -> Option<(String, String)> {
        Some((self.leer(RED)?, self.leer(CLAVE)?))
    }

    pub fn guardar_wifi(&self, red: &str, clave: &str) -> Result<()> {
        self.escribir(RED, red)?;
        self.escribir(CLAVE, clave)
    }

    pub fn credenciales(&self) -> Option<Credenciales> {
        Some(Credenciales {
            client_id: self.leer(CLIENT_ID)?,
            client_secret: self.leer(CLIENT_SECRET)?,
        })
    }

    pub fn guardar_credenciales(&self, id: &str, secreto: &str) -> Result<()> {
        self.escribir(CLIENT_ID, id)?;
        self.escribir(CLIENT_SECRET, secreto)
    }

    pub fn sesion(&self) -> Option<Sesion> {
        serde_json::from_str(&self.leer(SESION)?).ok()
    }

    pub fn guardar_sesion(&self, sesion: Option<&Sesion>) -> Result<()> {
        match sesion {
            Some(s) => self.escribir(SESION, &serde_json::to_string(s)?),
            None => {
                self.nvs.remove(SESION)?;
                Ok(())
            }
        }
    }

    /// Cómo es el fondo del monitor serial, para dibujar bien el QR.
    pub fn fondo_oscuro(&self) -> bool {
        self.nvs.get_u8(FONDO_OSCURO).ok().flatten() != Some(0)
    }

    pub fn guardar_fondo_oscuro(&self, oscuro: bool) -> Result<()> {
        Ok(self.nvs.set_u8(FONDO_OSCURO, oscuro.into())?)
    }

    pub fn borrar_todo(&self) -> Result<()> {
        Ok(self.nvs.erase_all()?)
    }

    // Se guardan como "blob" porque los textos normales tienen un tope de 4000
    // bytes, y la sesión de TIDAL podría acercarse.
    fn leer(&self, nombre: &str) -> Option<String> {
        let mut datos = vec![0; self.nvs.blob_len(nombre).ok()??];
        let leidos = self.nvs.get_blob(nombre, &mut datos).ok()??.len();
        datos.truncate(leidos);
        String::from_utf8(datos).ok()
    }

    fn escribir(&self, nombre: &str, valor: &str) -> Result<()> {
        Ok(self.nvs.set_blob(nombre, valor.as_bytes())?)
    }
}
