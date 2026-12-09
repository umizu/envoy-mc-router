use envoy_proxy_dynamic_modules_rust_sdk::*;

mod inspector;
mod packet;
mod proxy;

declare_all_init_functions!(init, 
    listener: new_listener_filter_config, 
    network: new_network_filter_config_function);

fn init() -> bool {
    true
}

fn new_listener_filter_config<EC: EnvoyListenerFilterConfig, ELF: EnvoyListenerFilter>(
    _envoy_filter_config: &mut EC, // handle to set things up once per config
    _name: &str,                   // filter_name
    _config: &[u8],                // filter_config (JSON bytes)
) -> Option<Box<dyn ListenerFilterConfig<ELF>>> {
    return Some(Box::new(inspector::InspectorConfig::new()));
}

fn new_network_filter_config_function<EC: EnvoyNetworkFilterConfig, ENF: EnvoyNetworkFilter>(
    _envoy_filter_config: &mut EC,
    _name: &str,
    config: &[u8],
) -> Option<Box<dyn NetworkFilterConfig<ENF>>> {
    return Some(Box::new(proxy::ProxyConfig::new(config)?));
}
