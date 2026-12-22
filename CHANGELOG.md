# Changelog

## Unreleased

* `humanize` now cleans prose next to a bare URL instead of leaving the whole line untouched.
* `check` finds comments after an apostrophe in JSX text, YAML and other sources. One `don't` used to hide every comment below it.

## 1.2.0 (2026-12-17)

* `check --json` prints one JSON object per finding for CI and agents.
* New `unsafe_default` category: a role picker whose default is admin, owner or superuser.
* Interface copy rules for greeting headers, status filler and `reimagined`; Open Sans joins the stock fonts.
* `humanize` no longer leaves an orphan `?` or empty parentheses after deleting a phrase.
* Agent skill in `skills/deslop` with a brief, a screen contract and a check loop.

## 1.1.0 (2026-12-16)

* `check` covers interfaces: HTML, Vue, Svelte and the UI side of CSS, JSX and TSX.
* Eight chapter guide in `docs/guide`, extended bibliography.
* Examples with real reports for text, code and landing pages.
* `humanize` keeps URLs, links and tags intact and is idempotent.
* SVG strip handles nested and self closing metadata elements.

## 1.0.0 (2026-12-16)

* `check` for prose, source code, SVG, PNG and JPEG.
* `humanize` for prose rewrite with case matching and code protection.
* `strip` for SVG, PNG and JPEG metadata.
* Docs: topics, annotated papers, internals.
