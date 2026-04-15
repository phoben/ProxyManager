use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxySource {
    pub id: String,
    pub name: String,
    pub http_port: u16,
    pub https_port: u16,
    pub socks_port: Option<u16>,
    pub process_name: Option<String>,
    pub is_builtin: bool,
}

impl ProxySource {
    pub fn http_proxy_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.http_port)
    }

    pub fn https_proxy_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.https_port)
    }

    pub fn socks_proxy_url(&self) -> Option<String> {
        self.socks_port.map(|p| format!("socks5://127.0.0.1:{}", p))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxySourcesConfig {
    pub presets: Vec<ProxySource>,
    pub customs: Vec<ProxySource>,
}

impl Default for ProxySourcesConfig {
    fn default() -> Self {
        Self {
            presets: vec![
                ProxySource {
                    id: "clash_verge".to_string(),
                    name: "Clash Verge".to_string(),
                    http_port: 7897,
                    https_port: 7897,
                    socks_port: Some(7890),
                    process_name: Some("clash-verge.exe".to_string()),
                    is_builtin: true,
                },
                ProxySource {
                    id: "clash_for_windows".to_string(),
                    name: "Clash for Windows".to_string(),
                    http_port: 7890,
                    https_port: 7890,
                    socks_port: Some(7891),
                    process_name: Some("Clash for Windows.exe".to_string()),
                    is_builtin: true,
                },
                ProxySource {
                    id: "v2rayn".to_string(),
                    name: "V2RayN".to_string(),
                    http_port: 10808,
                    https_port: 10808,
                    socks_port: Some(10809),
                    process_name: Some("v2rayN.exe".to_string()),
                    is_builtin: true,
                },
            ],
            customs: vec![],
        }
    }
}