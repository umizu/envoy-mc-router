# envoy-mc-router

A pair of Envoy Proxy extensions ([mc-router/](./mc-router/)) that route Minecraft clients based on the requested server address. This allows for hosting multiple minecraft servers behind the same IP:Port.

![diagram](./diagram.png)

## Overview

The custom module is a small library compiled as a shared object file, loaded by Envoy at runtime ([details on Dynamic Modules](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/advanced/dynamic_modules#dynamic-modules)).

Routing is done by two filters. The `mc_inspector` *listener filter* peeks at the incoming Handshake and stores the server address in filter state. The `mc_proxy` *network filter* then looks that address up in its configured routes and sets `envoy.tcp_proxy.cluster`, so `tcp_proxy` sends the connection to the matching upstream. Connections with an invalid handshake or no matching route are dropped.

example mc_proxy config

```envoy.yaml
...
          filter_name: mc_proxy
          filter_config:
            "@type": "type.googleapis.com/google.protobuf.Struct"
            value:
              routes:
              - hostname: tundra.example.com
                cluster: tundra
              - hostname: savanna.example.com
                cluster: savanna
...
```

## Demo

To try it out, add these entries to `/etc/hosts`

```
127.0.0.1 tundra.example.com
127.0.0.1 savanna.example.com
```

and run the containers ([compose.yaml](./compose.yaml))

```
docker compose up
```
