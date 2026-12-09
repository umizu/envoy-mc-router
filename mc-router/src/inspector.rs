use crate::packet::{Parse, parse_handshake};
use envoy_proxy_dynamic_modules_rust_sdk::*;

pub const SERVER_ADDRESS_KEY: &str = "envoy.filters.listener.mc_inspector.server_address";
type Status = abi::envoy_dynamic_module_type_on_listener_filter_status;

pub struct InspectorConfig;

impl InspectorConfig {
    pub fn new() -> Self {
        Self
    }
}

impl<ELF: EnvoyListenerFilter> ListenerFilterConfig<ELF> for InspectorConfig {
    fn new_listener_filter(&self, _envoy: &mut ELF) -> Box<dyn ListenerFilter<ELF>> {
        Box::new(Inspector)
    }
}

struct Inspector;

impl<ELF: EnvoyListenerFilter> ListenerFilter<ELF> for Inspector {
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
                envoy_log_trace!("mc_inspector; server_address:{}", host.server_address);
                envoy_filter.set_filter_state_bytes(
                    SERVER_ADDRESS_KEY.as_bytes(),
                    host.server_address.as_bytes(),
                );
                Status::Continue
            }
            Parse::NeedMore => Status::StopIteration,
            Parse::Invalid => {
                envoy_filter.close_socket(Some("invalid handshake"));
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
