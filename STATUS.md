# SigmaOS-pacman-alternatives — Status

> **Last Inspected:** 2026-12-25 | **Component ID:** `sigmaos-pacman-alternatives` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** update-alternatives model: link groups, priority-based selection, auto/manual mode
- **Working State**: Working — CLI verified end-to-end
- **Declared Maturity**: Beta
- **Test Evidence**: 16 tests green (auto priority selection, manual pinning vs new installs, remove-reselect, group deletion, all 6 error variants, tie-break); e2e: install×2+slave → show → manual pin survives prio-40 install → auto reselects → remove → group gone; bad priority exits 1.
- **Next Milestone**: filesystem symlink application mode, --install/--remove CLI parity with update-alternatives(1), slave auto/ manual sub-modes, /var/lib/dpkg/alternatives text format compat
- **CI Workflows**: scaffold workflows present; candidate for `cargo test` matrix
- **Git State**: Local commit; GitHub repo creation pending (rate limit)

## 2. What's implemented

`alternatives.rs` (`Mode`, `Slave`, `Member`, `LinkGroup` best/selected, `AlternativesDb` install/remove/set_auto/set_manual/links/group, `AltError`) · CLI `install`/`remove`/`auto`/`manual`/`list`/`show`/`demo` with `--state` JSON persistence (atomic rename).

## 3. Architecture

Single mechanism-only module over the fleet `ComponentLifecycle` scaffold; pure model + serde JSON, `#![forbid(unsafe_code)]`.

## 4. Honest limits & scope split

Decision model only — no symlink creation. Fills the update-alternatives gap left by `SigmaOS-pacman`/`dpkg`/`apt` published components.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Beta`
- **Next milestone:** symlink application mode, update-alternatives(1) CLI parity, dpkg alternatives text format
- **Test evidence:** 16 tests green; CLI e2e verified (install/remove/auto/manual/show/list, slave links, JSON persistence)
- Declared next milestone: symlink application mode, update-alternatives(1) CLI parity, dpkg alternatives text format
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
