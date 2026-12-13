# practicefusion

Unofficial; not affiliated with or endorsed by Practice Fusion or any
practice.

`practicefusion` is for anyone whose doctor's office runs on Practice
Fusion and gives its patients the Patient Fusion portal. It will sign in to
Patient Fusion as you, through Practice Fusion's patient API (the PDS API),
and read your own records, writing them as `records-stream/v1` for
[medrec](https://github.com/own-your-health/medrec-cli) and any other
reader of the stream. It is read-only.

This is the first scaffold: profiles, `info`, `completions` and
`self-update`. The sign-in and the reads arrive once Practice Fusion issues
the app's credentials; `docs/api.md` records the route as known so far.

## Install

```sh
cargo install --git https://github.com/own-your-health/practicefusion-cli --locked
# or download a release: practicefusion-<target>.tar.gz, then `practicefusion self-update` later
```

## Use

```sh
practicefusion profiles add me
practicefusion profiles list
practicefusion profiles remove me --force
practicefusion info --json
```

Every command that reads the portal will take `--profile <NAME>`. There is no
default profile, no variable or setting picks one, and a lone profile is never
picked. `profiles`, `info`, `self-update` and `completions` take
no `--profile`; given one, they are exit 2.

| Command | Output schema |
| --- | --- |
| `profiles list` / `add` / `rename` / `remove` / `leftovers` | `profile-list/v1` / `profile-change/v1` / `profile-leftovers/v1` |
| `info` | `cli-info/v1`: profiles `health-records/v1` and `documents/v1`, capability `login-profiles` |

Exit codes: 0 ok, 2 usage (a profile that is not configured, or one added
twice, among them), 6 `profiles remove` without a terminal to ask on and
without `--force`.

## The sign-in page

The app's registered redirect is
`https://own-your-health.github.io/practicefusion-cli/callback`, a static
page (`site/callback.html`) that passes Patient Fusion's answer on to
`practicefusion auth login` waiting on `http://127.0.0.1:7471/callback`. It
keeps nothing and sends nothing elsewhere. The same site serves the
[privacy](https://own-your-health.github.io/practicefusion-cli/privacy) and
[terms](https://own-your-health.github.io/practicefusion-cli/terms) pages
the app registration names.

## Development

`make verify` runs fmt-check, clippy, the tests and the smoke test. The
tests are offline and keep their config in a temporary directory. See
`AGENTS.md` and `CONTRIBUTING.md`.

## License

Copyright (C) 2026 Caleb Piekstra. Licensed under the GNU Affero General
Public License, version 3 only (AGPL-3.0-only); see LICENSE.
