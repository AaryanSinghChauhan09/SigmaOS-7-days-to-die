# SigmaOS-7-days-to-die

Survival game model.

## Overview

`SigmaOS-7-days-to-die` — Survival game model. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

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

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
