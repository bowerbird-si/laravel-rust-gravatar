# 0005: One fixture set, owned here, with `differences.json` as the contract with the Go port

Date: 2026-12-05

## Context

The Rust and Go ports of `creativeorange/gravatar` are built in tandem. The kit's parity contract
gives one port ownership of `conformance/`; the other copies the fixtures with `kit parity sync` and
must use the same ability ids.

## Decision

- This repository owns `conformance/`. `conformance/php/generate.php` runs real package code; a
  test-only `Creativeorange\Gravatar\get_headers()` function intercepts `exists()` so no case touches
  the network. Every case runs on a fresh instance except the steps of a sequence.
- PHP's result and the port's result are compared in one vocabulary (`url`, `error`, `exists`, `steps`).
- `conformance/fixtures/differences.json` is hand-maintained (`[regenerate] hand_maintained`) and
  lists every case where a port differs from PHP: `port` when both ports agree, `rust` or `go` when
  they don't. A Rust test per diverged ability checks the recorded result.
- Ability ids are 32, one per upstream ability and one per PHP behaviour the ports don't reproduce.
  Quirks get their own row, so the row for an ability stays `covered` when its normal behaviour
  matches.
- Fixture files and `parity.toml` carry no email address and no `mailto:`: the docs site publishes
  both and rejects any.

## Consequences

- Coverage is covered rows over all rows: 16 of 32 (50%), although most of the 399 cases match PHP exactly.
- The Go port pins a commit of this repository and mirrors the 31 ids; its own email rule's results
  are recorded under `go`.
- The agent that writes a new PHP case adds an entry to `differences.json` when a port differs, and
  tells the other port's session.
