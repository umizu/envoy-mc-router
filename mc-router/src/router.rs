use crate::packet::{Parse, parse_handshake};
use envoy_proxy_dynamic_modules_rust_sdk::*;
type Status = abi::envoy_dynamic_module_type_on_listener_filter_status;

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
        _envoy_filter: &mut ELF,
    ) -> abi::envoy_dynamic_module_type_on_listener_filter_status {
        abi::envoy_dynamic_module_type_on_listener_filter_status::StopIteration
    }

    fn on_data(
        &mut self,
        envoy_filter: &mut ELF,
        _data_length: usize,
    ) -> abi::envoy_dynamic_module_type_on_listener_filter_status {
        let Some(buf) = envoy_filter.get_buffer_chunk() else {
            return Status::StopIteration;
        };

        match parse_handshake(buf.as_slice()) {
            Parse::Done(host) => {
                envoy_log_info!("routing to {}", host.server_address);
                envoy_filter.set_requested_server_name(&host.server_address);
                Status::Continue
            }
            Parse::NeedMore => Status::StopIteration,
            Parse::Invalid => {
                envoy_filter.close_socket(Some("invalid_minecraft_handshake"));
                Status::StopIteration
            }
        }
    }

    fn max_read_bytes(&mut self, _envoy_filter: &mut ELF) -> usize {
        300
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
