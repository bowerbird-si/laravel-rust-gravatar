# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case in `cases/` through
`creativeorange/gravatar` 1.0.26 on Laravel 13.45.0 and writes the results to `fixtures/`. The Rust
tests in `crates/core/tests/conformance.rs` compare this crate with them, and the Go port
(`laravel-go-gravatar`) reads the same files.

```text
conformance/
├── cases/       hand-written inputs, one case per call or scenario, each with a stable id
├── php/         Composer project pinning creativeorange/gravatar 1.0.26 and laravel/framework 13.45.0
├── fixtures/    generated PHP output + manifest.json + the hand-maintained differences.json
└── generate.sh  the regeneration command named in parity.toml
```

## Cases and fixtures

| File | What it holds |
| --- | --- |
| `cases/urls.json` | `get()` with the default group, named groups and inline arrays: every parameter, default and edge of the query string. |
| `cases/fallbacks.json` | `fallback()` with every keyword and URL PHP's filter accepts or rejects, and the same values configured instead. |
| `cases/sequences.json` | Several calls on one `Gravatar` instance, which show PHP's fallback leaking between calls. |
| `cases/emails.json` | 252 addresses through Laravel's `required|email` rule: structure, quoted local parts, Unicode, length limits, control and format characters. |
| `cases/exists.json` | The real `exists()` with canned answers from `get_headers()`. |

A case names its `op` and what the call takes:

- `get`, `fallback_get`: `email` (or `email_hex` for bytes that aren't UTF-8), then `fallback` for
  `Gravatar::fallback(…)->get(…)`, and either `group` (a name, or `null`) or `inline` (the array passed
  to `get()`).
- `exists`: `email` and `headers`, the array `get_headers()` answers with, or `false` for a failed
  request.
- `hash_only`: replays the private `hashEmail()` expression on an address `get()` rejects, to pin
  PHP's `trim()` and `strtolower()`.

A case may carry a `config`: an object whose `default` entry is merged over PHP's shipped defaults
and whose other entries become named groups. With `replace_config` it replaces the whole
configuration instead. `sequences.json` holds `steps` that share one instance.

`php/generate.php` writes one fixture per file. Each case gets its `input` and what PHP returned in
`php`: `ok`, `php_type` and `value`, or `error_class` and `error_message`; `exists` also records the
`requested_url` and `request_count`. PHP notices are dropped. `fixtures/manifest.json` carries the
provenance: `format_version`, the generator, the PHP version, the package and extension versions and
the shipped configuration. `fixtures/differences.json` is hand-maintained and listed under
`[regenerate] hand_maintained`.

Every case runs on a fresh `Gravatar`, except the steps of a sequence, so PHP's leaked fallback can't
reach an unrelated case.

### The vocabulary

Both sides are compared in one form:

- `{"url": "…"}`: a URL.
- `{"error": "invalid-email" | "unknown-group" | "invalid-group-name" | "invalid-fallback" | "invalid-rating" |
  "invalid-size" | "invalid-extension"}`: a rejection. PHP's `InvalidEmailException` and its
  `TypeError` for an unknown group are written this way too.
- `{"exists": {"url": "…", "result": …}}`: an `exists()` probe. `result` is PHP's answer as it
  was, the `strpos()` offset or `false`, and `"true"`, `"false"` or `"error"` for a port.
- `{"steps": […]}`: a sequence, one entry per step.

### Differences

A case where a port deliberately differs from PHP is listed in `fixtures/differences.json` with the
ability it belongs to, the reason, what PHP does and what the port gives instead: `port` when both
ports agree, `rust` or `go` when they don't. An entry with only `go` means this crate matches PHP
there, and the other way round. The Rust test of each ability checks that every listed case gives the
promised result, and that every other case matches PHP.

A value PHP treats as absent (`null`, `false`, `0`, `""`) is run as the parameter left out, which is
how the typed API says the same thing. Any other value goes through this crate's own parser, so its
error is the recorded result. When a fixture's configuration holds a group
whose name this crate refuses, the case records `invalid-group-name`: the configuration can't be
written.

### The count

`[fixtures] count` in `parity.toml` is the number of cases in `urls.json`, `fallbacks.json`,
`sequences.json`, `emails.json` and `exists.json`. `manifest.json` repeats it as `case_count`.

## Regenerate

```sh
scripts/kit parity regenerate
scripts/kit parity check
```

`scripts/kit parity regenerate` runs `conformance/generate.sh` in the PHP 8.5 image pinned in
`parity.toml`. It installs Composer and calls `generate.php`, which sets `arg_separator.output` to `&`.
Fixtures generated outside that image are never committed; CI regenerates them there and fails when
the committed files differ, and its `kit-parity-regenerated` artifact holds the files to commit when
the change is intended. Never edit a generated fixture by hand.

## Add a case

1. Add the case to the right file in `cases/` with a unique `id` and a one-sentence `description`.
2. Regenerate and read the diff in `fixtures/`.
3. If both ports deliberately differ, add an entry to `fixtures/differences.json` with the ability
   and the reason; the Rust test of that ability then checks it.
4. Tell the Go port's session about new cases or format changes.

## Sharing with the Go port

The Rust repository owns `conformance/`. The Go port pins a commit of this repository in its
`parity.toml` with
`[fixtures] source = "github.com/bowerbird-si/laravel-rust-gravatar@<sha>:conformance/fixtures"` and
`path = "testdata/conformance"`, and updates its copy with `scripts/kit parity sync`. The ability ids
in both `parity.toml` files are the same.
