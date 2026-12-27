# Spec Delta

## Purpose

Select a direct or named SOCKS5 path for each DNS query and client flow using ordered zone rules, explicit prefixes and learned addresses.

## ADDED Requirements

### Requirement: Portable ordered zone policy
The gateway SHALL load ordered TOML zones and bind them by name to independently configured outbounds. It SHALL preserve lexical file order, first-match precedence, domain suffixes and regex semantics. Existing zone files with desktop route fields MUST work without access to the named devices or files.

#### Scenario: Existing zone files are portable
- **GIVEN** multiple zone files, including one with a `dev` target absent from the gateway
- **WHEN** the operator binds several zones to one proxy and another zone to a different proxy
- **THEN** the gateway uses those bindings without consulting desktop route targets
- **AND** changing a proxy endpoint requires no zone edits

#### Scenario: Invalid policy fails before traffic is accepted
- **WHEN** a zone has no binding, a binding references a missing zone, names or assignments conflict, or a rule is invalid
- **THEN** startup fails with the offending zone or file identified instead of silently routing affected traffic elsewhere

### Requirement: Ordered zone selection for DNS
The gateway SHALL use the first matching zone's configured resolver list and send proxied DNS over TCP through its assigned SOCKS5 endpoint. Proxied zones that can match names MUST declare at least one resolver. Unmatched queries SHALL use the configured direct resolvers in order. A successful answer SHALL select the same path for subsequent traffic subject to destination rules.

#### Scenario: Earlier inclusive zone wins
- **GIVEN** an inclusive zone for `alpha.test` bound to one proxy before an exclusive zone bound to another
- **WHEN** the peer queries `api.alpha.test` or a name matching the first zone's regex
- **THEN** the query uses only the first zone's resolvers via its proxy
- **AND** a connection to an unpinned address in the answer uses that same proxy

#### Scenario: Proxied name rule has no resolver
- **WHEN** an inclusive zone with a domain or regex, or any exclusive zone, is assigned to a proxy without a zone resolver
- **THEN** gateway startup fails and names the zone rather than inheriting direct DNS

#### Scenario: Static-only zone needs no DNS
- **WHEN** an inclusive zone has only static prefixes and no resolvers
- **THEN** the gateway accepts the zone and applies its outbound to those prefixes without matching DNS queries

### Requirement: Exclusive-zone exceptions
The gateway SHALL skip an exclusive zone for excluded names or patterns and continue matching subsequent zones. An excluded IPv4 CIDR in a matched exclusive zone SHALL select direct traffic only for the matching addresses, without changing the DNS path or the other answers.

#### Scenario: Mixed address answer
- **WHEN** a matched name resolves to one address in an exclusion CIDR and one outside it, neither statically pinned
- **THEN** resolution uses the exclusive zone's proxy
- **AND** the excluded address goes direct and the other address uses that proxy

#### Scenario: Excluded name with no other match
- **WHEN** the peer looks up a subdomain of an excluded suffix or a name matching an exclusion regex and no other zone matches
- **THEN** the gateway uses the configured default resolvers directly, in order
- **AND** flows to the returned addresses go direct absent a higher-priority destination rule

### Requirement: Static destination precedence
The gateway SHALL protect loopback and gateway-local services, then apply inclusive static routes by longest prefix before DNS-derived decisions. Exclusive-zone CIDRs MUST NOT create positive routes. Destinations without a static or learned decision SHALL use direct egress.

#### Scenario: Pin resolver and application destinations independently of DNS
- **GIVEN** a static `192.0.2.0/24` prefix on one outbound and a more specific `192.0.2.53/32` resolver pin on another
- **WHEN** the peer connects to either destination without a preceding lookup
- **THEN** the resolver uses the more specific outbound and other addresses in the prefix use the broader one
- **AND** these pins override a conflicting learned decision or exclusive-zone exclusion
- **AND** a previously unknown address outside the static rules goes direct

#### Scenario: Local services remain private
- **WHEN** a literal address or DNS answer points to loopback, a gateway-local control or proxy endpoint, or the tunnel gateway itself
- **THEN** the gateway does not forward the connection to a host service or SOCKS provider
- **AND** only the designated tunnel DNS service accepts requests at the virtual gateway

### Requirement: DNS decisions are usable immediately
The gateway SHALL preserve real A and AAAA answers and make exact-address decisions available before replying, including on cache hits. Decisions MUST NOT cover neighboring addresses. Conflicting live DNS paths for the same unpinned address MUST fail closed for new flows until unambiguous.

#### Scenario: Client connects as soon as DNS returns
- **WHEN** the peer receives a fresh or cached positive answer and immediately opens a connection
- **THEN** the connection uses the selected path with no background route-installation delay
- **AND** an unrelated adjacent address does not inherit that path

#### Scenario: Shared address across zones
- **GIVEN** two live answers for the same unpinned IP require different outbounds
- **WHEN** the peer starts a new flow to that address
- **THEN** the gateway rejects that flow without changing already established flows
- **AND** once only one binding remains valid, new flows use its path

### Requirement: DNS binding integrity
The gateway SHALL learn only addresses in the answer section owned by the queried name or reached through its CNAME chain. It MUST NOT serve a positive address answer if any required decision cannot be retained for its remaining lifetime. Cache hits MUST NOT extend binding expiry.

#### Scenario: Response includes unrelated addresses
- **WHEN** a query for `alias.test` returns a CNAME to `target.test`, an address for that target and unrelated address records
- **THEN** the target address inherits the query's selected path
- **AND** unrelated answers and additional records do not change destination routing

#### Scenario: Insufficient space for a complete answer
- **GIVEN** retaining every required binding would displace a still-live decision
- **WHEN** the gateway processes a fresh or cached multi-address answer
- **THEN** it returns SERVFAIL without publishing a partial set of bindings or evicting live decisions

#### Scenario: Cached lookup near expiry
- **WHEN** the peer repeats a lookup shortly before a learned decision expires
- **THEN** the cached answer does not restart the binding lifetime
- **AND** after expiry, new flows use the remaining policy while established flows retain their original path

### Requirement: Independent fail-closed outbounds
The gateway MUST retain policy when a proxy disappears or rejects traffic. It SHALL fail affected flows on that path only. Uncached DNS requests SHALL retry eligible upstreams only within that path and return SERVFAIL on exhaustion. Recovery SHALL work for new requests without restarting the gateway.

#### Scenario: A resolver fails
- **WHEN** an upstream times out, returns SERVFAIL or REFUSED, or cannot be reached through its proxy
- **THEN** the gateway tries the next configured resolver on the same path
- **AND** a valid negative answer such as NXDOMAIN ends resolution

#### Scenario: Proxy is absent at startup or lost later
- **WHEN** a configured endpoint is unreachable at startup or stops accepting connections
- **THEN** uncached queries for the affected zone fail after bounded retries and its static and learned flows cannot fall back to another path
- **AND** cached answers cannot cause a failed connection to retry directly
- **AND** unrelated direct and healthy proxy traffic continues

#### Scenario: Proxy returns
- **WHEN** the missing SOCKS service resumes and the peer retries a lookup or connection
- **THEN** the gateway uses the original configured endpoint again without policy edits
