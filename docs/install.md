# Install myip

## Download a release binary

Download the archive for your platform from the [latest release](https://github.com/jazzplato/myip/releases/latest) together with `SHA256SUMS`: Linux x86_64 and aarch64 (static musl), macOS x86_64 and aarch64, Windows x86_64. In the directory that holds them, check the archives before you run one. `shasum` ships with macOS and with Perl on Linux; where it is missing, `sha256sum --check --ignore-missing SHA256SUMS` does the same. The loop verifies the build attestation of every file named `myip-v*`:

```sh
shasum -a 256 -c --ignore-missing SHA256SUMS
(for f in myip-v*; do [ -f "$f" ] || continue; gh attestation verify "$f" -R jazzplato/myip || exit "$?"; done)
```

The binaries are not notarized. If macOS refuses one that a browser downloaded, run `xattr -d com.apple.quarantine myip`; `gh release download` and `curl` do not set that flag.

## Build from crates.io

Use Rust 1.85 or newer.

```sh
cargo install myip --locked
```

`myip --version` from a release binary prints the version, the short commit it was built from and that commit's date in UTC, for example `myip 0.2.0 (f02e182 2026-11-22)`, so a bug report says exactly which build it is. A build from crates.io or a plain `cargo build` has no repository to ask and prints just `myip 0.2.0`. `myip` never checks for updates.

## CA certificates in minimal containers

`myip` checks the certificate of every server against the CA certificates of the system and carries none of its own. A minimal container image, such as `debian:stable-slim`, has none, so every request fails with `No CA certificates were loaded from the system`; `myip public` and the ipinfo.io lookup then add a hint to stderr (the exit code and stdout do not change). Install the `ca-certificates` package in the image, or give `myip` a bundle of certificates: `SSL_CERT_FILE` names one file and `SSL_CERT_DIR` a directory of them.

```sh
docker run --rm -v /etc/ssl/certs/ca-certificates.crt:/ca.crt:ro -e SSL_CERT_FILE=/ca.crt -v "$PWD/myip:/myip:ro" debian:stable-slim /myip public
```
