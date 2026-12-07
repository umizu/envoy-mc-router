# envoy-mc-router

A proof-of-concept Envoy Proxy extension that routes Minecraft clients based on their requested server address. This allows for hosting multiple minecraft servers behind the same IP.

## Overview

This custom extension is a small Rust library built as a shared object (.so) file, loaded by Envoy at runtime and runs as a listener filter ([details](https://www.envoyproxy.io/docs/envoy/latest/intro/arch_overview/advanced/dynamic_modules#dynamic-modules)).

## Usage

To try it out, add these to your `/etc/hosts`

```
127.0.0.1 tundra.example.com
127.0.0.1 savanna.example.com
```

and run the containers ([compose.yaml](./compose.yaml))

```
docker compose up
```
