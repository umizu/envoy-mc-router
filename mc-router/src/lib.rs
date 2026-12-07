use envoy_proxy_dynamic_modules_rust_sdk::*;

mod router;
mod packet;

declare_listener_filter_init_functions!(init, new_listener_filter_config);

fn init() -> bool {
    true
}

fn new_listener_filter_config<EC: EnvoyListenerFilterConfig, ELF: EnvoyListenerFilter>(
    _envoy_filter_config: &mut EC, // handle to set things up once per config
    _name: &str,                   // filter_name
    _config: &[u8],                // filter_config (JSON bytes)
) -> Option<Box<dyn ListenerFilterConfig<ELF>>> {
    Some(Box::new(router::FilterConfig::new()))
}
