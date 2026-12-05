# 0001: Email addresses follow Laravel for Rust's `email` rule

Date: 2026-12-05

## Context

PHP's `Gravatar::checkEmail()` validates with Laravel's `required|email` rule, which runs
`egulias/email-validator`. The port needs a definition of a valid address, and applications using the
port validate the same addresses with the framework's `Rule::email()`. Running PHP on a corpus of 252
addresses showed that the two rules disagree in 46 places: PHP accepts RFC comments, domain literals,
NUL bytes and local parts over 64 bytes, and rejects emoji and some 63-byte domain labels
([egulias/EmailValidator#417](https://github.com/egulias/EmailValidator/issues/417)).

## Decision

`laravel_rust_gravatar_core::is_valid_email` is the framework's rule, adapted from `valid_email` in
laravel-rust-http 0.2.0 because the framework doesn't re-export it
([laravel/rust-framework#884](https://github.com/laravel/rust-framework/issues/884)). The address is
checked as given, before trimming, as PHP does. Every disagreement with PHP is a case in
`conformance/cases/emails.json` and an entry in `conformance/fixtures/differences.json`; the ability
`gravatar.email.validate` is `diverged`.

## Consequences

- An address a Laravel for Rust form accepts has a Gravatar URL; one it rejects is `Error::InvalidEmail`.
- The port does not reproduce egulias' quirks, so 39 corpus cases differ from PHP by design.
- When the framework re-exports the rule or changes it, switch to the re-export or follow the change,
  regenerate nothing, and re-run the corpus: `crates/core/tests/conformance.rs::emails_match_php_except_the_listed_differences`
  lists every new disagreement.
- The Go port validates with its own rule and records its own results under `go` in `differences.json`.
