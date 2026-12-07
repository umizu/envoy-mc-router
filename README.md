# envoy-mc-router

A proof-of-concept Envoy Proxy extension [(mc-router/)](./mc-router/) that routes Minecraft clients based on the requested server address. This allows for hosting multiple minecraft servers behind the same ip:port.

## Overview

The custom module is a small library compiled as a shared object file, loaded by Envoy at runtime to run as a **listener filter** ([details on Dynamic Modules](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/advanced/dynamic_modules#dynamic-modules)).

Routing is performed by mc-router peeking the incoming Handshake to set the `requested_server_name`, in conjunction with the `sni_cluster` and `tcp_proxy` network filters so the connection is directed to the correct upstream. Connections with no match are dropped.

![diagram](./diagram.png)

## Usage

To try it out, add these to `/etc/hosts`

```
127.0.0.1 tundra.example.com
127.0.0.1 savanna.example.com
```

and run the containers ([compose.yaml](./compose.yaml))

```
docker compose up
```
