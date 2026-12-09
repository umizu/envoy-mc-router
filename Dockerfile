# Builds mc-router (libmc_router.so) and layers it onto the exact Envoy dev
# image referenced in compose.yaml.
#
# mc-router's Cargo.toml pins the dynamic-modules Rust SDK to this same
# commit via a git dependency, so the ABI matches the Envoy binary loading it.
ARG ENVOY_SHA=924f0e11a55f71dda09774c895bf44e159d2a359

FROM rust:slim-bookworm AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /src/mc-router

# Fetch the dependencies first to leverage Docker cache.
COPY mc-router/Cargo.toml mc-router/Cargo.lock ./
RUN mkdir src && echo "" > src/lib.rs
RUN cargo fetch --locked
RUN rm -rf src

# Then copy the rest of the source code and build the library.
COPY mc-router/src ./src
RUN cargo build --release --locked

FROM envoyproxy/envoy:dev-${ENVOY_SHA}
ENV ENVOY_DYNAMIC_MODULES_SEARCH_PATH=/usr/local/lib
COPY --from=builder /src/mc-router/target/release/libmc_router.so /usr/local/lib/libmc_router.so
CMD [ "envoy", "-c", "/etc/envoy/envoy.yaml", "--component-log-level", "dynamic_modules:trace" ]
