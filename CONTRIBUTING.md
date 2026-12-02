# Contributing

1. `make verify` must pass: fmt-check, clippy with warnings denied, the
   tests, the smoke test.
2. Fixtures follow Practice Fusion's public API documentation for field
   names, types and codes; every value is invented, never a copy of a real
   answer.
3. No personal data anywhere: code, docs, commit messages, pull requests,
   issues. `tests/no_personal_data.rs` enforces the shapes; review the rest.
4. A new API call comes with its entry in `docs/api.md`. A call that is not
   a read needs a change to the read-only rule in `AGENTS.md` first.
5. A change to `site/callback.html`'s inline script or style needs its CSP
   hash recomputed: `printf '%s' '<the exact inline text>' | openssl dgst
   -sha256 -binary | base64`.
6. Squash merges only, with an approval and green CI.
