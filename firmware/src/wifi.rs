//! Conexión a la red WiFi.

use std::net::Ipv4Addr;

use anyhow::{anyhow, Result};
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::wifi::{AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi};

pub struct Wifi {
    wifi: BlockingWifi<EspWifi<'static>>,
}

impl Wifi {
    pub fn nuevo(modem: Modem<'static>, eventos: EspSystemEventLoop) -> Result<Self> {
        // `None`: que ESP-IDF no guarde otra copia de la clave por su cuenta.
        let wifi = EspWifi::new(modem, eventos.clone(), None)?;
        Ok(Wifi {
            wifi: BlockingWifi::wrap(wifi, eventos)?,
        })
    }

    pub fn conectar(&mut self, red: &str, clave: &str) -> Result<Ipv4Addr> {
        let configuracion = ClientConfiguration {
            ssid: red
                .try_into()
                .map_err(|_| anyhow!("el nombre de la red pasa de 32 letras"))?,
            password: clave
                .try_into()
                .map_err(|_| anyhow!("la clave pasa de 64 letras"))?,
            // Es el mínimo aceptado: con WPA2 también entran las redes WPA3.
            auth_method: if clave.is_empty() {
                AuthMethod::None
            } else {
                AuthMethod::WPA2Personal
            },
            ..Default::default()
        };
        self.desconectar()?;
        self.wifi
            .set_configuration(&Configuration::Client(configuracion))?;
        self.wifi.start()?;
        self.wifi.connect()?;
        self.wifi.wait_netif_up()?;
        self.ip().ok_or_else(|| anyhow!("la red no dio una IP"))
    }

    pub fn desconectar(&mut self) -> Result<()> {
        if self.wifi.is_started()? {
            self.wifi.stop()?;
        }
        Ok(())
    }

    /// La IP de la placa, o `None` si no está conectada.
    pub fn ip(&self) -> Option<Ipv4Addr> {
        if !self.wifi.is_connected().unwrap_or(false) {
            return None;
        }
        let ip = self.wifi.wifi().sta_netif().get_ip_info().ok()?.ip;
        (!ip.is_unspecified()).then_some(ip)
    }

    /// Redes cercanas con su señal, de la más fuerte a la más débil.
    pub fn buscar_redes(&mut self) -> Result<Vec<(String, i8)>> {
        if !self.wifi.is_started()? {
            self.wifi
                .set_configuration(&Configuration::Client(ClientConfiguration::default()))?;
            self.wifi.start()?;
        }
        let mut redes: Vec<(String, i8)> = self
            .wifi
            .scan()?
            .into_iter()
            .filter(|r| !r.ssid.is_empty())
            .map(|r| (r.ssid.to_string(), r.signal_strength))
            .collect();
        redes.sort_by_key(|r| -i32::from(r.1));
        // Un router con varias antenas aparece repetido: basta con la más fuerte.
        let mut vistas = std::collections::HashSet::new();
        redes.retain(|r| vistas.insert(r.0.clone()));
        Ok(redes)
    }
}
