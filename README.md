# myip

See the local and public egress IPs of a host, container, or Kubernetes pod.

## Which public IP is my Kubernetes pod using?

Run this inside the container whose outbound traffic you want to check.

```sh
myip -4 all --verify
```

Example excerpt with documentation-only addresses:

```text
[public]
  203.0.113.7 (IPv4, observed by one.one.one.one, verified: 3 of 3 providers agree)
…
[highlights]
  NAT: this machine sends from 10.244.1.7 (private) but the internet sees 203.0.113.7 (IPv4); something in between (NAT, a proxy or a VPN) rewrites the address
  kubernetes  pod 10.244.1.7, node 192.168.49.2, egress 10.244.1.7, public 203.0.113.7
```

Start with the **public IP** when troubleshooting an external allowlist. It is the address the probe providers saw. Confirm the path to your service if it uses different routing, a proxy, or an egress gateway. Pod and node IPs appear when supplied through the Downward API.

[Run the demo in a disposable pod](docs/kubernetes-egress.md) or use an [existing workload](docs/kubernetes-egress.md#check-an-existing-workload).

## Install

Download a [prebuilt binary](https://github.com/jazzplato/myip/releases/latest) for Linux, macOS, or Windows, or install with Cargo.

```sh
cargo install myip --locked
```

See the [install guide](docs/install.md) for verification and container certificate setup.

## Common commands

| Command | Use it to |
| --- | --- |
| `myip public` | Print your public IP with provider fallback. Add `--verify` to cross-check it. |
| `myip local` | Find local addresses, interfaces, and the local egress address. |
| `myip where` | Identify the host, container, or pod environment. |
| `myip all` | Combine the three reports and compare local and public addresses. |

## Docs

- [CLI reference](docs/cli-reference.md) for options, output formats, ipinfo.io lookups, and privacy.
- [Scripts and agents](docs/automation.md) for structured output, exit codes, and partial results.
- [Contributing](CONTRIBUTING.md) for development and repository checks.

[Browse the docs online](https://github.com/jazzplato/myip/tree/master/docs) if you opened this README from a release archive.
