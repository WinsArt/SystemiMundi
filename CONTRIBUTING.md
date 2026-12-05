# Contributing to SystemiMundi

*Deutsch: [CONTRIBUTING.de.md](CONTRIBUTING.de.md)*

Thanks for your interest! The essentials:

## Licence of your contributions
- Code is under **Apache-2.0**; docs, teaching material and scenarios under **CC BY 4.0**
  (licence of every file: `REUSE.toml`).
- By contributing (pull request, patch) you place it under the same licence as the file you change or
  create (Apache-2.0, section 5). There is no separate agreement.
- Please only submit content you created yourself or have the rights to.

## Data
Datasets only as a data pack with source, retrieval date and licence (`docs/data.md`).
Data under an NC licence (non-commercial only) is allowed but must be labelled as such.

## Code
- Code, identifiers, comments, commit messages and docs in **English**. German translations of docs
  live in `docs/de/`; all texts of the web page are in `web/i18n.js` (currently English only).
- Work on a branch (e.g. `feature/age-groups`, `fix/...`, `ci/...`) and open a pull request to `main`.
  `main` is what the web page publishes; CI runs for pull requests and for `main`, not for every push
  to a branch.
- Before a pull request: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`; after changes to `web/`: `npm ci` and `npm run typecheck` in `web/`
  (`docs/web.md`).
- Rules on determinism and style: `docs/determinism.md`, `docs/architecture.md`.

## Assumptions and perspectives
Every model number needs a source and a justification. If you consider a different assumption more
plausible, add it as an alternative (scenario) instead of silently replacing the existing one.
