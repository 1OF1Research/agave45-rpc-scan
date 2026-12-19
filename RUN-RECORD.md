# Run record — agave45-rpc-scan — 2026-12-19

Built and tested 2026-12-19 on the Muse VM (rustc from
`~/.cargo/bin`, edition 2021, single file, no dependencies).

## Source of the rules (firsthand)

Anza's Agave v4.5 branch CHANGELOG.md, section 4.5.0 → RPC →
Deprecations, read firsthand 2026-12-19: "The `rpc_accounts_scan`
RPC methods are deprecated" followed by the six method names, and
"The `/v0/circulating-supply` endpoint is deprecated." Section
4.5.0 → RPC → Changes: "`getFeeForMessage` now computes the fee
from the message alone. It no longer returns `null` when the
message's recent blockhash has expired or its durable nonce is
invalid…" Release timing: Agave v4.5.0 tagged 2026-12-08 for
general adoption, feature activations from 2026-12-14 (Anza
release reporting; Solana Changelog, solana.com, 2026-12-03 and
2026-12-17 issues).

## Tests

`tests/run_tests.sh` — 15 checks, all PASS, run twice with the
same result (full output saved in tests/test-output.txt):

- build with rustc: PASS
- bad.js (planted deprecated use): exit 1, exactly 3 deprecated
  findings (2 methods + the endpoint), exactly 1 advisory
  (getFeeForMessage): PASS ×4
- clean.ts (no deprecated use + identifier-boundary traps
  `getSupplyChain`, `mygetProgramAccountsCache`,
  `getTokenAccountsByOwnerName`): exit 0, zero findings: PASS ×2
- edge.rs (name alone on a line; name after a dot; snake_case
  lookalike): exit 1, exactly 2 deprecated findings: PASS ×2
- whole fixtures directory: exit 1, 5 deprecated + 1 advisory: PASS ×2
- `--json` mode on bad.js: exit 1, `deprecated_findings: 3`: PASS ×2
- missing path and no arguments: exit 2 each: PASS ×2

## Build faults found and fixed during the pass

1. First test run: `rustc: not found` — rustc lives in
   `~/.cargo/bin` and is not on this shell's PATH. The test script
   now falls back to `$HOME/.cargo/bin/rustc`. Not a code fault.
2. Second run: edge.rs returned 4 findings instead of 2 — the
   fixture's own header comments named the methods in backticks,
   and the scanner flags comment mentions by design (safe
   direction, stated in the README). The fixture's comments were
   reworded; the scanner was not changed. Final run: all pass.

## Sensitivity

- Text matching, not parsing: a deprecated name inside a comment
  or a string is flagged (safe direction); a name built by string
  concatenation at runtime is not seen.
- Whole-identifier matching depends on the identifier alphabet
  `[A-Za-z0-9_$]`; a name glued to another character class (for
  example a Unicode letter) would be treated as bounded and could
  false-positive.
- The rule list is frozen at the 4.5.0 changelog as read on
  2026-12-19; a later 4.5.x patch adding a deprecation would not
  be in this list until the packet is refreshed.
