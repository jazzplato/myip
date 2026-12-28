# myip

`myip` is a command-line tool for checking your public IP, inspecting local network interfaces and outbound source addresses, and identifying whether you’re running on a host, in a container, or in a Kubernetes pod.

## Install

**Prebuilt binaries.** Download the archive for your platform from [GitHub Releases](https://github.com/jazzplato/myip/releases/latest). Linux and macOS builds are available for x86-64 and ARM64. Windows builds are available for x86-64. Verify the download using the [installation guide](docs/install.md), extract it, and move `myip` (or `myip.exe` on Windows) to a directory on your `PATH`.

**Cargo.** Build from crates.io with Rust 1.85 or newer.

```sh
cargo install myip --locked
```

Check the installation and try a public IP lookup.

```sh
myip --version
myip public
```

## Use myip

| To find out | Run |
| --- | --- |
| Your public IP, with fallback across HTTPS providers | `myip public` |
| Whether independent providers agree on your public IP | `myip public --verify` |
| Your interfaces and the local source address selected for the outbound route probe | `myip local` |
| Whether you’re running on a host, in a container, or in a pod | `myip where` |
| Your public IP, local interfaces, and execution environment in one report | `myip all` |
| Your IP details from ipinfo.io as JSON, or just one field | `myip` or `myip city` |

## Examples

**Check what changes when you connect to a VPN.** Run `myip all` before and after connecting. Compare the local egress address and the public IP. Use `myip local` to inspect interfaces without making outbound requests.

**Debug a Kubernetes IP allowlist.** Run `myip -4 all --verify` inside the workload container to compare its local IPv4 source address with the public IPv4 address seen by the probe providers. The report includes pod and node addresses when supplied through the Downward API. See the [Kubernetes egress walkthrough](docs/kubernetes-egress.md) for the sample output, how to run the demo, and how to interpret the result.

## Documentation

- [Installation](docs/install.md) covers verification, supported binaries, and container CA certificates.
- [CLI reference](docs/cli-reference.md) covers options, output formats, ipinfo.io lookups, and privacy.
- [Scripts and agents](docs/automation.md) covers JSON fields, exit codes, and partial results.
- [Contributing](CONTRIBUTING.md) covers development and repository checks.

[Browse the docs online](https://github.com/jazzplato/myip/tree/master/docs) if you opened this README from a release archive.
