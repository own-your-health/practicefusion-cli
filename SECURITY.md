# Security

Report a vulnerability privately through GitHub's "Report a vulnerability"
(Security tab), not in an issue.

## What practicefusion touches

- Today it contacts no server except GitHub, for `self-update`. The sign-in
  and reads, once built, go to Practice Fusion's patient API over https
  only (`docs/api.md`).
- The config file holds the profile names.
- The OAuth redirect page (`site/callback.html`, on GitHub Pages) runs one
  inline script, pinned by its hash in the page's Content-Security-Policy,
  that forwards the sign-in's answer to `http://127.0.0.1:7471/callback` on
  the same computer. It loads nothing else, keeps nothing and sends
  nothing elsewhere. The one-time code it carries can be redeemed only
  with the app's client secret, which never leaves the computer.

## What practicefusion never does

- Writes to Practice Fusion or a practice.
- Sends a record or its contents anywhere but stdout or a file you name.
- Prints, logs or puts on a command line a password, token, client secret
  or cookie.
