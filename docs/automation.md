# Using myip in scripts and agents

Use `--json` with an explicit subcommand. The output is a compact JSON document with `schema_version: 1` and diagnostics go to stderr. Allow additional keys in that schema version and treat `null` as missing information. The text layout can change between releases.

| Task | Command | JSON to inspect |
| --- | --- | --- |
| Get the public IPv4 address | `myip -4 --json public` | `.ip`, `.error`, `.attempts` |
| Cross-check public IPv4 across independent operators | `myip -4 --json public --verify` | `.ip`, `.verified`, `.families[].status` |
| Inspect local interfaces and egress | `myip --json local` | `.interfaces`, `.egress` |
| Identify the execution environment | `myip --json where` | `.environment`, `.kubernetes`, `.container` |
| Inspect the whole egress path | `myip --json all --verify` | `.public`, `.local`, `.where`, `.highlights` |

`local` and `where` make no outbound requests. `public` and `all` contact external providers. With `--verify`, they query all eligible providers. Bare `myip`, `myip FIELD`, and `myip public FIELD` return ipinfo.io's response, outside the versioned schema.

## Check exit status and partial results

- **0** means the command completed. `all` can return 0 with a failed section. Inspect `.public.error` and `.local.error`, and require any value your next step uses.
- **1** covers failed lookups, failed interface enumeration for `local`, or stdout write errors. `public --verify` also returns 1 if it cannot verify any address family.
- **2** means invalid arguments. A usage error can occur before a JSON document is emitted.
- **3** means providers disagreed on an IP within an address family. Inspect the report before taking action. Do not use it as an allowlist address.

Here is a shell example that emits a verified IPv4 address from an otherwise potentially partial `all` report. It requires `jq` and fails if the public IP is missing, even when `myip all` exits 0.

```sh
(
  report=$(myip -4 --json all --verify) || exit "$?"
  printf '%s\n' "$report" | jq -er 'select(.schema_version == 1) | .public.ip // empty'
)
```

Use [the CLI reference](cli-reference.md) for full options, provider rules, and [exit codes](cli-reference.md#exit-codes). See [the Kubernetes egress guide](kubernetes-egress.md) for interpreting pod, node, and egress addresses.
