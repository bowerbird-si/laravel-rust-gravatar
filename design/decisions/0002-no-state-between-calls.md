# 0002: Nothing is stored between calls

Date: 2026-12-05

## Context

PHP's `Gravatar` is a singleton that stores the fallback in `$this->fallback` from `fallback()` and
from the first `get()`. The stored value leaks into later calls: after a `get()`, `exists()` sends
`d=mp` and answers `true` for every address; after an `exists()`, `get()` sends `d=404`.
`conformance/cases/sequences.json` records six such sequences.

## Decision

The core `Gravatar` is immutable: the `default` settings and the named groups. `with()` and `fallback()`
return an owned `PendingUrl` that holds its own `Overrides`, layered over `default`, then the group,
then its own changes in order. Each call builds its URL from these layers without cloning them.
Groups live behind an `Arc`, so cloning the builder is cheap.

## Consequences

- The six sequences differ from PHP: ability `gravatar.fallback.sticky-state` is `diverged`.
- A service can be shared by every request. There is no reset method and none is needed.
- `PendingUrl` owns a clone of the builder, so it has no lifetime and can be returned from a function.
