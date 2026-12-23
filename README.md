# SigmaOS-proxy-manager

System proxy configuration for SigmaOS.

## Features

- **Proxy Types**: HTTP, HTTPS, SOCKS4, SOCKS5
- **Proxy Management**: Add, remove, list, enable/disable proxies
- **System Proxy**: Set system-wide proxy
- **Application Proxies**: Per-application proxy assignments
- **Bypass List**: Configure proxy bypass domains
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/proxy-manager.json`

## CLI

```
sigmaos-proxy-manager add <id> <host> <port> [kind]
sigmaos-proxy-manager remove <id>
sigmaos-proxy-manager list
sigmaos-proxy-manager set-system <proxy-id>
sigmaos-proxy-manager set-app <app-id> <proxy-id>
sigmaos-proxy-manager path
```

## Build & Test

```sh
cargo build
cargo test
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-network-config](https://github.com/AaryanSinghChauhan09/SigmaOS-network-config) — SigmaOS network configuration for hosts, DNS, and network interfaces
- [SigmaOS-vpn-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-vpn-manager) — VPN profile and connection management
- [SigmaOS-web-proxy](https://github.com/AaryanSinghChauhan09/SigmaOS-web-proxy) — SigmaOS web proxy manager
