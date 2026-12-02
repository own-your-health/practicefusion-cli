# AGENTS.md — practicefusion-cli

`practicefusion` is a read-only CLI for Practice Fusion's patient portal
(Patient Fusion). It will sign in as the patient through Practice Fusion's
patient API (the PDS API, OAuth 2) and emit `records-stream/v1` for medrec,
a personal medical-records system (`medrec import --from practicefusion`).
It conforms to piekstra-cli/1 and the `health-records/v1` and
`documents/v1` profiles, on the `pk-cli-*` crates from
[cli-common](https://github.com/piekstra/cli-common) and `pk-med-records`
from [medical-common](https://github.com/own-your-health/medical-common).
Every `pk-cli-*` stays on the cli-common tag medical-common pins.

## Layout

| File | Owns |
|---|---|
| `src/cli.rs` | the clap tree |
| `src/app.rs` | the commands, argument checks and output |
| `site/` | the GitHub Pages site: the OAuth redirect page, privacy and terms |
| `docs/api.md` | the route decision and what is known of the API |

## Medical data rules

These are the project's rules and are not negotiable.

- The repository carries no personal data, in code, fixtures, docs,
  commits, pull requests or issues: no names, practices a user goes to, ids
  or real answers. Fixtures come from Practice Fusion's public API
  documentation with invented values; `tests/no_personal_data.rs` scans
  every tracked file.
- Records and their contents are never sent to an outside service: no
  health-data aggregator, cloud OCR or other company's API.
- No FHIR, SMART or DICOM libraries, no aggregators, no one else's
  integration. General-purpose crates are fine.
- Read-only: only the API's reads, with read scopes.
- No credential, token, client secret or cookie is printed, logged or put
  on a command line.
- Patient accounts only. A clinician or staff account holds other people's
  records and is never signed in to or read.

## Profiles

A profile is cli-common's (`pk_cli_config::profile`): configured with
`profiles add`, resolved by name, never defaulted. Every command that will
read the portal requires `--profile`.

## Tests are offline, always

`cargo test` reads no real keychain item, contacts nothing beyond loopback,
opens nothing on screen and reads no real record.
`tests/cli_surface.rs` drives the binary with a per-test `XDG_CONFIG_HOME`.

`make verify` = fmt-check, clippy, test, smoke.
