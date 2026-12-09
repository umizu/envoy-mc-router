use envoy_proxy_dynamic_modules_rust_sdk::*;
use serde::Deserialize;
use std::{collections::HashMap, sync::Arc};

use crate::inspector;

#[derive(Deserialize)]
struct RawConfig {
    routes: Vec<RawRoute>,
}

#[derive(Deserialize)]
struct RawRoute {
    hostname: String,
    cluster: String,
}

pub struct ProxyConfig {
    routes: Arc<HashMap<String, String>>,
}

impl ProxyConfig {
    pub fn new(cfg: &[u8]) -> Option<Self> {
        let raw: RawConfig = match serde_json::from_slice(cfg) {
            Ok(r) => r,
            Err(e) => {
                envoy_log_error!("invalid proxy config: {}", e);
                return None;
            }
        };
        let routes = raw
            .routes
            .into_iter()
            .map(|r| (r.hostname, r.cluster))
            .collect();
        Some(Self {
            routes: Arc::new(routes),
        })
    }
}

impl<ENF: EnvoyNetworkFilter> NetworkFilterConfig<ENF> for ProxyConfig {
    fn new_network_filter(&self, _envoy: &mut ENF) -> Box<dyn NetworkFilter<ENF>> {
        return Box::new(Proxy {
            routes: Arc::clone(&self.routes),
        });
    }
}

struct Proxy {
    routes: Arc<HashMap<String, String>>,
}

impl<ENF: EnvoyNetworkFilter> NetworkFilter<ENF> for Proxy {
    fn on_new_connection(
        &mut self,
        envoy_filter: &mut ENF,
    ) -> abi::envoy_dynamic_module_type_on_network_filter_data_status {
        let opt = envoy_filter.get_filter_state_bytes(inspector::SERVER_ADDRESS_KEY.as_bytes());
        match opt {
            Some(buf) => {
                if let Ok(requested_hostname) = str::from_utf8(&buf) {
                    if let Some(cluster) = self.routes.get(requested_hostname) {
                        envoy_log_trace!(
                            "mc_proxy; conn_id:{} hostname:{}, cluster:{}",
                            envoy_filter.get_connection_id(),
                            requested_hostname,
                            cluster,
                        );
                        envoy_filter
                            .set_filter_state_typed(b"envoy.tcp_proxy.cluster", cluster.as_bytes());
                    }
                }
            }
            None => {
                // connection will be sent to tcp_proxy fallback
                envoy_log_warn!("mc_proxy; server_address key missing")
            }
        }

        abi::envoy_dynamic_module_type_on_network_filter_data_status::Continue
    }
}
