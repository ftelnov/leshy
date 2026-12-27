# Tasks

## 1. Preserve the default DNS deployment

- [ ] 1.1 Add feature-gated `leshy` and `leshy-gateway` targets and isolate platform dependencies. Verify default and gateway-only builds and `cargo check --all-targets --all-features`.
- [ ] 1.2 Share the library modules and extract message-level DNS resolution with an injectable transport. Run existing cache, TTL, matching, failover and reload tests against the desktop adapter.
- [ ] 1.3 Add CLI regression coverage for discovered and explicit DNS configs and generated service commands. Verify the default process needs no gateway settings and opens no WireGuard socket.
- [ ] 1.4 Document the optional build and invocation alongside the existing DNS quickstart. Check both binaries' help output against the documented commands.

## 2. Load portable gateway policy

- [ ] 2.1 Parse the peer, virtual resolver, direct upstreams, named SOCKS5 endpoints and zone mappings. Test invalid keys, addresses, duplicate bindings and missing references with diagnostics that omit secrets.
- [ ] 2.2 Load ordered TOML zones with optional desktop route metadata. Verify synthetic fixtures with and without `dev` or `via` fields give identical gateway decisions without reading target files.
- [ ] 2.3 Compile domain, regex, static prefix and exclusion rules. Test ordered matches, longest-prefix selection, explicit resolver pins, conflicting prefixes, invalid includes and large generated rule sets.
- [ ] 2.4 Require resolvers on proxied name rules. Test that a missing list rejects inclusive name matches and exclusive catch-alls, accepts inclusive static-only zones and preserves desktop default DNS.
- [ ] 2.5 Add a minimal configuration reference and synthetic example. Verify the example loads with locally generated test keys and rejects an incomplete policy before accepting traffic.

## 3. Establish rootless packet ingress

- [ ] 3.1 Implement the WireGuard UDP listener, peer validation, timers and shutdown. Test handshake and reconnect with a standard peer, rejection of unauthorized inner sources, bind errors and port release.
- [ ] 3.2 Connect authenticated packets to the in-memory TCP/IP stack. Verify IPv4 and IPv6 TCP and UDP round trips with correct reply addresses and no host TUN or network administration capability.
- [ ] 3.3 Add a gateway-only `aarch64-linux-android` build and document the Termux CLI prerequisites. Verify an arm64 executable starts unprivileged and a standard client can establish a tunnel.

## 4. Forward direct and proxied flows

- [ ] 4.1 Add direct sockets and SOCKS5 CONNECT using numeric destinations. Test concurrent streams against distinct proxy fixtures, including half-close, address-family refusal and no second DNS lookup.
- [ ] 4.2 Implement per-outbound UDP support and SOCKS5 UDP ASSOCIATE. Verify replies, control-channel closure, disabled UDP and association refusal without alternate-path retries.
- [ ] 4.3 Bind each flow to its selected path and enforce local-service protection, timeouts and resource limits. Test that idle cleanup frees state and failures leave unrelated flows intact.

## 5. Connect DNS to forwarding decisions

- [ ] 5.1 Serve DNS over UDP and TCP only at the virtual resolver. Verify direct resolver order and per-zone TCP DNS through the assigned proxy using request logs from isolated fixtures.
- [ ] 5.2 Derive exact A/AAAA decisions from the queried owner and reachable CNAMEs. Test mixed exclusions, cyclic aliases, unrelated answers and additional records.
- [ ] 5.3 Publish binding batches before replying. Test immediate connections, zero TTL, cache hits near expiry, cache eviction and conflicting paths. Force capacity exhaustion and verify SERVFAIL with no partial updates or live binding loss.
- [ ] 5.4 Apply local protection, static precedence, learned paths and the direct default to new flows. Test literal IPs, adjacent addresses and established flows across a change in DNS decisions.
- [ ] 5.5 Enforce bounded same-path resolver retries. Test timeout, SERVFAIL, REFUSED, negative answers, missing proxy at startup, loss after a cache hit and recovery without a restart.
- [ ] 5.6 Document selection order, resolver requirements, UDP capability, failure behavior and the limits of DNS-based classification. Check each illustrated decision against a synthetic policy test.

## 6. Verify both runtimes end to end

- [ ] 6.1 Run an unprivileged Linux gateway with an independent WireGuard peer and two SOCKS5 fixtures. Verify simultaneous paths and confirm from destination and resolver logs that stopping either proxy causes no traffic to move to a different path.
- [ ] 6.2 Exercise the documented arm64 Termux build with a standard peer, virtual DNS, direct and proxied flows, independent proxy restarts and gateway shutdown. Record results including unchanged host DNS and routes.
- [ ] 6.3 Run `make test`, `cargo test --all-features` and `make integration-test`. Confirm the existing Linux and macOS DNS checks and gateway checks pass before release.
