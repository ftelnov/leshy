# Design

## Context

Leshy already has ordered zone matching, DNS caching and upstream failover. `DnsHandler::new` also constructs a `RouteManager`, and the handler installs host routes in a background task. The gateway must instead select an outbound for each connection, including connections opened immediately after a DNS response.

## Goals / Non-Goals

**Goals:** Share DNS and policy semantics between the default DNS server and an opt-in, unprivileged gateway for Linux and Android/Termux. Interoperate with a standard WireGuard peer and multiple independently configured SOCKS5 endpoints.

**Non-goals:** Host network configuration, managing proxy processes, embedded VPN clients, an Android UI, multi-peer management and live gateway policy reload. The desktop server retains its existing reload behavior.

## Decisions

### 1. Separate entry points, shared library

Keep `leshy` as Cargo's `default-run`. Use a default `desktop` feature and an opt-in `gateway` feature, with `required-features` for each binary. `cargo build --release --no-default-features --features gateway --bin leshy-gateway` must exclude desktop route, service and watcher dependencies. Default builds and `cargo install leshy` continue to provide the DNS server. Both features must coexist.

Replace duplicate module declarations in `src/main.rs` with library imports. Extract message-level resolution, cache handling, upstream selection and retry from `src/dns/handler.rs`. Inject the upstream transport. The desktop adapter retains Hickory server binding, kernel routes and reload. The gateway adapter owns its virtual resolver and address decisions. A no-op route backend would still couple DNS to host networking and would not solve the first-connection race.

### 2. Accept packets and forward flows in userspace

```mermaid
flowchart LR
    Peer["WireGuard peer"] <-->|UDP| Ingress
    subgraph Gateway["leshy-gateway"]
        Ingress["Authenticated ingress"] <--> Stack["TCP/IP stack"]
        Stack <-->|Virtual DNS| Resolver["Resolver + cache"]
        Resolver -->|Answer bindings| Policy["Destination policy"]
        Stack <-->|Other flows| Policy
        Resolver <-->|Resolver path| Dial["Outbound sockets"]
        Policy <--> Dial
    end
    Dial <--> Direct["Direct"]
    Dial <--> Proxies["Named SOCKS5 endpoints"]
```

Use the [BoringTun library](https://github.com/cloudflare/boringtun) with an ordinary UDP socket and one configured peer. Drive protocol timers during idle periods, update the return endpoint only after authentication, and check the inner source against assigned addresses. Feed accepted IP packets to an in-memory stack such as [netstack-smoltcp](https://docs.rs/crate/netstack-smoltcp/latest). Encapsulate its replies for the peer. This avoids privileged TUN devices and lets each flow select its own outbound.

Track flows by protocol and both socket addresses. Pin the path at creation; bound queues, handshakes and idle lifetimes. Direct flows use ordinary sockets. SOCKS5 CONNECT uses the selected numeric destination to avoid a second lookup. UDP ASSOCIATE requires an enabled, capable endpoint; keep its control connection open and validate the relay and reply addresses. Reject unsupported flows without changing the route. Release state on close, timeout or shutdown.

### 3. Bind zone names to outbounds

`leshy-gateway <gateway.toml>` reads a separate configuration with:

- **WireGuard:** UDP listen address, private key file, peer public key, allowed inner source addresses and virtual DNS address.
- **Policy:** ordered zone files from a directory, direct upstream resolvers, and a mapping from zone name to a named outbound or a local deny rule.
- **Outbounds:** SOCKS5 endpoint, UDP capability and optional additional static prefixes. Multiple zones can share one outbound. Direct is the built-in default for unclassified traffic.

Resolve relative paths from the gateway config. Reuse the TOML zone fields for domains, regexes, mode, DNS, TTL overrides and static routes. Accept legacy `route_type` and `route_target` as metadata; gateway bindings replace device and gateway lookup. Gateway-native zones need no desktop fields. Do not infer policy from names, file contents outside the zone schema, or proxy availability.

Compile one validated snapshot in lexical file order. Reject missing or duplicate bindings, malformed rules and conflicting equal prefixes. Require explicit resolvers for every proxied exclusive zone (even with no exclusions) and every proxied inclusive zone with domains or regexes. Inclusive static-only zones need no resolver. This check is gateway-only: the desktop server keeps its default upstream behavior. Reject incomplete policy at startup, but check proxy reachability only when used.

### 4. Separate the DNS path from the data path

1. Handle only the virtual DNS address on TCP/UDP port 53 as gateway DNS. Match the query once. Use the assigned SOCKS5 endpoint for TCP DNS to numeric upstream addresses, or the direct resolver list for unmatched names. Retry transport failures, timeouts, SERVFAIL and REFUSED in order on the same path. Preserve negative answers, cache TTLs and request IDs.
2. Before returning a fresh or cached answer, follow CNAMEs from the queried owner within the answer section, stopping at repeated names. Collect only reachable A/AAAA records. Apply exclusions per address and publish the complete set of decisions atomically. Ignore unrelated records and additional sections for routing.
3. For non-resolver flows, deny loopback and gateway-local services first. Apply the most specific positive static prefix, then live DNS bindings, then direct. Exclusive-zone prefixes are exceptions, never positive routes. Conflicting live bindings for an unpinned address reject new flows until unambiguous. Existing flows keep their original path.
4. Proxy errors never remove rules or replay traffic elsewhere. Fail affected flows and return SERVFAIL when a lookup exhausts its eligible upstreams. Try the same configured endpoint on subsequent requests so recovery needs no policy change.

Track bindings separately from the response cache. Key them by queried name and exact IP. Use the remaining lifetime of the answer chain, with a short connection grace for zero TTL. Cache hits use the original deadlines; disabling or evicting a cache entry never drops a live route. Reclaim expired bindings before reserving space for a batch. If the batch cannot fit, keep all live decisions and return SERVFAIL without publishing any part of the batch.

Real answers preserve the DNS interface and allow per-address exclusions. Synthetic addresses could disambiguate shared hosting but would change client-visible answers and require another address lifecycle.

## Risks / Trade-offs

- **Names resolved outside the gateway** → Encrypted application DNS and cached addresses after expiry or restart can appear as unknown destinations. Document the boundary between static policy and learned decisions. Fail-closed applies to classified traffic.
- **Large rule sets** → Compile regexes and prefixes once and share immutable data across queries. Use generated test data to verify lookup costs and memory bounds.
- **Platform compatibility** → Verify the packet stack's IPv4/IPv6 paths on Linux and arm64 Android early. Exercise lifecycle and loss of a proxy independently of gateway shutdown.

## Migration Plan

Existing DNS deployments need no migration. Enabling the gateway requires a separate build, an explicit configuration and a peer configured to use its tunnel resolver. To roll back, disconnect the peer and stop the process. The gateway does not modify host routes, DNS settings or service registration.
