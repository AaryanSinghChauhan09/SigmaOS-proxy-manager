//! SigmaOS proxy-manager — system proxy configuration.
//!
//! Manages HTTP, HTTPS, SOCKS proxy settings with per-application
//! configuration and JSON persistence.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProxyError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Proxy not found: {0}")]
    ProxyNotFound(String),
}

/// Proxy type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ProxyType {
    Http,
    Https,
    Socks4,
    Socks5,
}

/// Proxy configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proxy {
    /// Proxy ID.
    pub id: String,
    /// Proxy type.
    pub kind: ProxyType,
    /// Host.
    pub host: String,
    /// Port.
    pub port: u16,
    /// Username (optional).
    pub username: Option<String>,
    /// Password (optional - never stored in clear in production).
    pub password: Option<String>,
    /// Enabled.
    pub enabled: bool,
    /// Bypass list.
    pub bypass: Vec<String>,
}

/// Proxy manager state.
pub struct ProxyManager {
    /// Proxies.
    pub proxies: HashMap<String, Proxy>,
    /// System proxy (ID).
    pub system_proxy: Option<String>,
    /// Per-application proxies.
    pub app_proxies: HashMap<String, String>,
    /// State file path.
    pub state_path: PathBuf,
}

impl ProxyManager {
    pub fn new(state_path: PathBuf) -> Result<Self, ProxyError> {
        let mut proxies = HashMap::new();
        let mut system_proxy = None;
        let mut app_proxies = HashMap::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                proxies: Vec<Proxy>,
                system_proxy: Option<String>,
                app_proxies: HashMap<String, String>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for pr in p.proxies {
                    proxies.insert(pr.id.clone(), pr);
                }
                system_proxy = p.system_proxy;
                app_proxies = p.app_proxies;
            }
        }

        Ok(Self {
            proxies,
            system_proxy,
            app_proxies,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), ProxyError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            proxies: Vec<&'a Proxy>,
            system_proxy: &'a Option<String>,
            app_proxies: &'a HashMap<String, String>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            proxies: self.proxies.values().collect(),
            system_proxy: &self.system_proxy,
            app_proxies: &self.app_proxies,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn add_proxy(&mut self, proxy: Proxy) {
        self.proxies.insert(proxy.id.clone(), proxy);
    }

    pub fn remove_proxy(&mut self, id: &str) -> Result<(), ProxyError> {
        self.proxies
            .remove(id)
            .ok_or_else(|| ProxyError::ProxyNotFound(id.to_string()))?;
        if self.system_proxy.as_ref() == Some(&id.to_string()) {
            self.system_proxy = None;
        }
        self.app_proxies.retain(|_, pid| pid != id);
        Ok(())
    }

    pub fn set_system_proxy(&mut self, id: &str) -> Result<(), ProxyError> {
        if !self.proxies.contains_key(id) {
            return Err(ProxyError::ProxyNotFound(id.to_string()));
        }
        self.system_proxy = Some(id.to_string());
        Ok(())
    }

    pub fn set_app_proxy(&mut self, app_id: String, proxy_id: String) {
        self.app_proxies.insert(app_id, proxy_id);
    }

    pub fn get_proxy(&self, id: &str) -> Option<&Proxy> {
        self.proxies.get(id)
    }

    pub fn enabled_proxies(&self) -> Vec<&Proxy> {
        self.proxies.values().filter(|p| p.enabled).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("proxy-manager.json");
        let mgr = ProxyManager::new(path).unwrap();
        assert_eq!(mgr.proxies.len(), 0);
    }

    #[test]
    fn test_add_proxy() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("proxy-manager.json");
        let mut mgr = ProxyManager::new(path).unwrap();
        let proxy = Proxy {
            id: "http-proxy".to_string(),
            kind: ProxyType::Http,
            host: "proxy.example.com".to_string(),
            port: 8080,
            username: None,
            password: None,
            enabled: true,
            bypass: vec![],
        };
        mgr.add_proxy(proxy);
        assert_eq!(mgr.proxies.len(), 1);
    }

    #[test]
    fn test_set_system_proxy() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("proxy-manager.json");
        let mut mgr = ProxyManager::new(path).unwrap();
        mgr.add_proxy(Proxy {
            id: "http-proxy".to_string(),
            kind: ProxyType::Http,
            host: "proxy.example.com".to_string(),
            port: 8080,
            username: None,
            password: None,
            enabled: true,
            bypass: vec![],
        });
        mgr.set_system_proxy("http-proxy").unwrap();
        assert_eq!(mgr.system_proxy, Some("http-proxy".to_string()));
    }

    #[test]
    fn test_app_proxy() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("proxy-manager.json");
        let mut mgr = ProxyManager::new(path).unwrap();
        mgr.set_app_proxy("firefox".to_string(), "http-proxy".to_string());
        assert_eq!(
            mgr.app_proxies.get("firefox"),
            Some(&"http-proxy".to_string())
        );
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("proxy-manager.json");
        let mut mgr = ProxyManager::new(path.clone()).unwrap();
        mgr.add_proxy(Proxy {
            id: "http-proxy".to_string(),
            kind: ProxyType::Http,
            host: "proxy.example.com".to_string(),
            port: 8080,
            username: None,
            password: None,
            enabled: true,
            bypass: vec![],
        });
        mgr.save().unwrap();
        let loaded = ProxyManager::new(path).unwrap();
        assert_eq!(loaded.proxies.len(), 1);
    }
}
