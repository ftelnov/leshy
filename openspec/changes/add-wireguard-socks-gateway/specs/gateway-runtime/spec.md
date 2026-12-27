# Spec Delta

## Purpose

Accept WireGuard traffic in userspace on Linux and Android/Termux while keeping the existing Linux and macOS DNS deployment the default.

## ADDED Requirements

### Requirement: DNS is the default deployment
The default build, `leshy` command and installed services SHALL retain the existing DNS server, configuration and kernel routing behavior without requiring gateway configuration, a WireGuard key, running proxies or an Android toolchain.

#### Scenario: Existing deployment starts unchanged
- **WHEN** an operator invokes `leshy` with a discovered or explicit legacy configuration, or uses `leshy service install` on Linux or macOS
- **THEN** the selected runtime is the DNS server, with no WireGuard listener
- **AND** sorted `config.d` loading, hot reload, DNS caching and failover, `dev` and `via` routes, static routes, aggregation and route failure handling remain available

#### Scenario: Installing the gateway does not switch modes
- **WHEN** both programs are installed and the operator runs `leshy config.toml`
- **THEN** Leshy uses the DNS-server configuration and does not start a gateway or modify service registration

### Requirement: Explicit rootless gateway
`leshy-gateway <gateway.toml>` SHALL run on arm64 Android under Termux and on Linux as an unprivileged user. It MUST NOT require a kernel tunnel, change host routing or DNS, claim Android's VPN slot, or manage external proxy processes.

#### Scenario: Start and stop alongside external proxies
- **GIVEN** a valid configuration, a user-accessible UDP port and independently managed SOCKS5 endpoints
- **WHEN** the operator starts the gateway and later terminates it
- **THEN** the gateway listens for WireGuard while running and releases its sockets on exit
- **AND** the external processes and host network configuration are unchanged

#### Scenario: Invalid gateway configuration
- **WHEN** the key file is missing, the peer or addresses are invalid, or the listen port is unavailable
- **THEN** the command exits unsuccessfully with an actionable diagnostic without printing secret material or falling back to the DNS server

### Requirement: Authenticated single-peer ingress
The gateway SHALL accept tunneled IP traffic only from its configured WireGuard peer and only for that peer's assigned source addresses. The gateway DNS service MUST be accessible inside the tunnel without opening a host DNS listener.

#### Scenario: Standard WireGuard client uses the tunnel resolver
- **GIVEN** a standard client configured with the gateway endpoint, both default routes and the virtual DNS address
- **WHEN** the client connects and issues DNS requests over UDP and TCP to the virtual resolver
- **THEN** it receives the corresponding replies through WireGuard
- **AND** the resolver is not exposed on host network interfaces

#### Scenario: Untrusted or misaddressed traffic
- **WHEN** a datagram is unauthenticated, belongs to an unknown peer, or contains an unassigned inner source address
- **THEN** no DNS lookup, proxy connection or direct connection is made on its behalf

### Requirement: Bidirectional flow forwarding
The gateway SHALL relay the peer's IPv4 and IPv6 TCP and UDP flows through the selected direct or SOCKS5 path and return responses to the originating flow. It MUST keep the selected path fixed for that flow and release closed or idle flow state.

#### Scenario: Independent paths operate concurrently
- **WHEN** the peer opens concurrent TCP flows through different proxies and a direct UDP flow, and the destinations respond
- **THEN** each response reaches the correct client flow over WireGuard with the expected source address and port
- **AND** closing one flow does not interrupt the others

#### Scenario: SOCKS5 datagram support
- **WHEN** a selected proxy accepts UDP ASSOCIATE and the peer sends UDP to a matching destination
- **THEN** datagrams and replies use that association and stop using it when the association closes

#### Scenario: The selected path cannot carry a protocol
- **WHEN** the peer sends UDP to a TCP-only proxy or the selected proxy refuses a destination address family
- **THEN** the unsupported flow fails without a direct or alternate-proxy retry
- **AND** supported traffic through that proxy continues to work
