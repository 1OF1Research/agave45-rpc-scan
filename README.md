# agave45-rpc-scan

A small, offline scanner for the Solana Agave 4.5 RPC changes.

Agave 4.5.0 — released by Anza for general adoption in December
2026 — deprecates the `rpc_accounts_scan` RPC methods and the
`/v0/circulating-supply` endpoint, and changes `getFeeForMessage`
so it no longer returns `null` when the message's recent blockhash
has expired or its durable nonce is invalid. Code that scans
accounts through the deprecated methods, or that treats a `null`
fee as "blockhash expired", will break quietly later. This tool
finds those places today.

## What it flags

| Rule | What | Source |
| --- | --- | --- |
| `DEPRECATED_METHOD` | `getProgramAccounts`, `getLargestAccounts`, `getSupply`, `getTokenLargestAccounts`, `getTokenAccountsByOwner`, `getTokenAccountsByDelegate` | Agave 4.5.0 changelog, RPC → Deprecations |
| `DEPRECATED_ENDPOINT` | the literal path `/v0/circulating-supply` | same section (it has also required `--full-rpc-api` since 4.4.2) |
| `CHANGED_BEHAVIOR` | `getFeeForMessage` | Agave 4.5.0 changelog, RPC → Changes: it now computes the fee from the message alone; use `isBlockhashValid` to validate a blockhash |

Method names match as whole identifiers only: `getSupplyChain` or
`mygetProgramAccountsCache` in your own code are never flagged.
Comment and string mentions of a method name are flagged — the
scanner reads text, not syntax — which is the safe direction for a
migration check.

## Usage

```
agave45-rpc-scan [--json] <file-or-dir>...
```

- Exit `0`: no deprecated use found. Exit `1`: deprecated use
  found. Exit `2`: usage error. Advisories (`CHANGED_BEHAVIOR`)
  never change the exit code.
- Directories are walked recursively; `.git`, `node_modules`,
  `target`, and `.svn` are skipped, and binary files are skipped.
- No network, no node, no wallet. It reads the files you name and
  nothing else.

## Build and test

No dependencies; one Rust file.

```
rustc --edition 2021 -O src/main.rs -o agave45-rpc-scan
tests/run_tests.sh   # builds, then checks the planted fixtures
```

The fixtures plant known cases: deprecated calls, the endpoint,
a `getFeeForMessage` null check, identifier-boundary traps that
must not match, and boundary placements that must.

## Honest bounds

- The rule list is exactly the 4.5.0 RPC deprecations and the one
  behavior change above, read from Anza's own v4.5 branch
  changelog on 2026-12-19. Other 4.5 changes (validator flags,
  CLI changes, txv1) are out of scope and are not checked.
- The deprecated methods are still answered by a 4.5 node; the
  changelog gives no removal date. This tool prepares for the
  removal, it does not claim the methods are gone.
