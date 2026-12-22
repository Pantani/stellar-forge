# Changelog

All notable changes to `stellar-forge` are documented in this file.

## Unreleased

### Added

- Release publishing fan-out for crates.io, Homebrew tap, APT via Cloudsmith, and Snap Store, with
  channel failures reported in a release summary instead of blocking GitHub Release binaries.
- Mainnet/pubnet confirmation guard: value-moving commands (`token create`/`mint`/`burn`,
  `token freeze`/`unfreeze`, `token clawback`, `wallet pay`, batch payments, and smart-wallet policy
  sends) now refuse to run on a `pubnet`/`mainnet` network unless `--yes` is passed. Dry-runs and
  SEP-7/build-only previews are still allowed.

### Changed

- Replaced the heavy async `reqwest` HTTP client with the lightweight blocking `ureq` client,
  dropping the `tokio`/`hyper`/`quinn` (QUIC) dependency stack and shrinking the build graph.
- Swapped the `cargo audit` security gate for `cargo deny check advisories` with a reviewed
  `deny.toml`, so documented, fix-less advisories can be acknowledged instead of leaving CI red.

### Fixed

- `amount_to_stroops` now rejects non-numeric amounts (e.g. `abc`, `1,000`, `+5`, `1e3`) up front
  instead of forwarding malformed values to the `stellar` CLI.
- Removed the redundant `package.homepage` manifest key that triggered a Cargo warning on every build.

## 0.1.0 - 2026-06-02

Initial public release of `stellar-forge`, a Rust CLI for manifest-driven Stellar workspaces.

### Added

- Project bootstrap templates for minimal contracts, fullstack apps, issuer wallets, merchant checkout, rewards loyalty, API-only, and multi-contract workspaces.
- Manifest-driven validation, project synchronization, dry-run planning, and generated helper files around `stellarforge.toml`.
- Lockfile and release artifact support through `stellarforge.lock.json`, `.env.generated`, `dist/deploy.<env>.json`, and release history helpers.
- Contract workflows for build, deploy, invoke, bindings, TTL, fetch, formatting, and linting through the official `stellar` CLI.
- Wallet, SEP-7, relayer, batch-payment, smart-wallet, token, SAC wrapper, and airdrop command families.
- Generated API, OpenAPI, relayer, frontend, and event-ingestion scaffolds with smoke-check support.
- Local development helpers for diagnostics, reseeding, smoke checks, release status, diff, drift, rollback, env export, and alias synchronization.
- GitHub release pipeline that packages Linux x86_64 and macOS x86_64/aarch64 binary archives with SHA-256 checksum files.
