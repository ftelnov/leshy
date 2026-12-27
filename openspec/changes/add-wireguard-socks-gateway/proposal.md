# Proposal

## Why

Leshy currently enforces DNS-based routing by modifying host routes. An optional userspace gateway would let an unprivileged process apply the same zone rules to a WireGuard peer's traffic on Linux and Android/Termux.

## What Changes

- Add `leshy-gateway <gateway.toml>` for a single authenticated WireGuard peer. Handle DNS, TCP and UDP without a kernel tunnel or host network changes.
- Bind ordered Leshy zones to named SOCKS5 endpoints. Support direct traffic, per-zone DNS over TCP, inclusive and exclusive rules, static prefixes and exact-address routing learned from DNS.
- Fail closed for queries and flows assigned to a proxy. Require explicit resolvers for proxied name rules and publish DNS answers only after securing their routing decisions. IPs without a static rule or live DNS binding go direct.
- Keep `leshy [config.toml]`, automatic config discovery, and the Linux/macOS service installation as the default DNS-server deployment. Existing `dev` and `via` configurations require no changes.

## Capabilities

### New Capabilities

- `gateway-runtime`: Explicit runtime selection, rootless WireGuard ingress, userspace connection forwarding, and coexistence with the default DNS deployment.
- `gateway-routing`: Zone-to-outbound policy, resolver selection, destination precedence, and independent failure and recovery of named outbounds.

### Modified Capabilities

None. There are no existing OpenSpec capability specs.

## Impact

- Share DNS and matching logic with the gateway while isolating desktop route management and service dependencies. Add gateway-only WireGuard, userspace TCP/IP and SOCKS5 dependencies.
- Test with synthetic zones, independent proxy fixtures and a standard WireGuard client. Verify Linux and Android arm64 builds and document the CLI configuration.
- Managing external proxies, configuring host networking, and providing a native Android application are outside this increment.
