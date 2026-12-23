# SigmaOS-7-days-to-die Component Wiki

Survival game model

## Component contract

- **Provides:** `sigmaos-7-days-to-die`
- **Maturity:** Implemented
- **Language:** rust

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

- Run the build/test/lint gates documented in `AGENTS.md` and `README.md`
  before committing (e.g. `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` for Rust crates).
- Agents must read `.agents/skills/sigmaos-7-days-to-die-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-7-days-to-die` provides survival-game tooling used by Debian-track desktop/gaming flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-7-days-to-die`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] 7-days-to-die runs on Debian trixie with Mesa/NVIDIA GPU drivers and Vulkan/OpenGL support.

## Maintenance & R&D (Debian-like stability)

- Track Debian game-engine stable releases and backport safe simulation semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every 7-days-to-die feature vs. Debian game reference behavior, with exit-code fidelity notes.
- Regression watch: run 7-days-to-die tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible game-asset output for deterministic desktop/gaming fixtures.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
