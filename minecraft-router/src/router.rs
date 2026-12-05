use envoy_proxy_dynamic_modules_rust_sdk::*;

pub struct FilterConfig;

impl FilterConfig {
    pub fn new() -> Self {
        Self
    }
}

impl<ELF: EnvoyListenerFilter> ListenerFilterConfig<ELF> for FilterConfig {
    fn new_listener_filter(&self, _envoy: &mut ELF) -> Box<dyn ListenerFilter<ELF>> {
        Box::new(Filter)
    }
}

struct Filter;

impl<ELF: EnvoyListenerFilter> ListenerFilter<ELF> for Filter {
    fn on_accept(
        &mut self,
        envoy_filter: &mut ELF,
    ) -> abi::envoy_dynamic_module_type_on_listener_filter_status {
        if let Some((ip, port)) = envoy_filter.get_remote_address() {
            envoy_log_info!("connection from {}:{}", ip, port);
        }

        abi::envoy_dynamic_module_type_on_listener_filter_status::Continue
    }

    fn on_data(
        &mut self,
        _envoy_filter: &mut ELF,
        _data_length: usize,
    ) -> abi::envoy_dynamic_module_type_on_listener_filter_status {
        abi::envoy_dynamic_module_type_on_listener_filter_status::Continue
    }

    fn max_read_bytes(&mut self, _envoy_filter: &mut ELF) -> usize {
        0
    }

    fn on_close(&mut self, _envoy_filter: &mut ELF) {}

    fn on_http_callout_done(
        &mut self,
        _envoy_filter: &mut ELF,
        _callout_id: u64,
        _result: abi::envoy_dynamic_module_type_http_callout_result,
        _response_headers: Vec<(EnvoyBuffer, EnvoyBuffer)>,
        _response_body: Vec<EnvoyBuffer>,
    ) {
    }

    fn on_scheduled(&mut self, _envoy_filter: &mut ELF, _event_id: u64) {}
}
