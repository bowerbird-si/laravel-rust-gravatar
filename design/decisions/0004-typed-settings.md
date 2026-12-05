# 0004: Settings are typed and checked where they are written

Date: 2026-12-05

## Context

PHP sends whatever a configuration array holds: any integer as the size, any string in the path as the
extension, any scheme as a fallback URL, and it silently leaves an unknown rating out.

## Decision

- `Size` is 1 to 2048 (Gravatar's range); `Rating` is one of `g`, `pg`, `r`, `x`, case-sensitive as
  in PHP; `Fallback` is one of the keywords Gravatar documents (PHP's seven, `404`, `initials`,
  `color`; `mm` is read as `mp`) or an `http`/`https` URL with a host, a path and no user
  information; `Extension` is `jpg`, `jpeg`, `png`, `gif` or `webp`, written in lower case. The
  extension list was agreed with the Go port; Gravatar ignores the extension, so it only has to look
  like an image.
- A keyword list is closed on purpose (the release audit's first finding). An earlier draft passed any
  lowercase word through so that new Gravatar keywords would work without a release; that let a typo
  reach Gravatar, and contradicted the promise that an unknown fallback is an error. A keyword
  Gravatar adds becomes a variant of the `#[non_exhaustive]` enum.
- `Debug` of `EmailHash` and `GravatarUrl` never prints the hash, and an error repeats a group name
  only when it has the shape of one: both come from an email address or from caller input, and
  `Debug` output and error messages end up in logs.
- The configured fallback passes the same check as `fallback()`'s argument.
- `GRAVATAR_*` variables use the same parsers; `none`, `off` or `0` leaves an optional setting out,
  and an invalid value stops the application from starting with the variable named.
- Environment booleans follow the framework (`1`, `on`, `yes` are true), not PHP's `=== true`.
- A URL without parameters has no trailing `?`.

## Consequences

- Abilities `gravatar.config.size.range`, `.max-rating.lenient`, `.force-extension.strict`,
  `.fallback.unvalidated`, `.fallback.invalid`, `.fallback.404`, `.fallback.url.scheme`,
  `.url.query.empty` and `.bool-truthiness` are `diverged`; each has a case in `differences.json`.
- URLs for every valid setting are byte-identical to PHP's (396 fixtures, 283 matching).
