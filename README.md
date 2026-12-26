# SigmaOS-pacman-alternatives

update-alternatives model — link groups, priority-based selection,
auto/manual mode, slave links.

- **Category:** Package Management
- **Engine:** pacman-alternatives
- **Tier:** 2
- **Language:** Rust
- **Provides:** alternatives-db, link-group, priority-selection

## What it does

- **`AlternativesDb`** — link path → `LinkGroup` map (e.g.
  `/usr/bin/editor` → nano/vim/emacs).
- **`LinkGroup`** — `Mode::Auto|Manual`, members with integer
  priorities and optional **slave links** (man-page companions),
  `best()` (highest priority, path-order tie-break, deterministic),
  `selected()` (manual choice pinned while member exists, else best).
- **Operations** — `install` (auto mode reselects best; manual mode
  never steals), `remove` (selected member → reselect best; last
  member removes the group like real update-alternatives),
  `set_auto`/`set_manual` (manual requires membership).
- **Typed `AltError`** — `UnknownLink`, `NotAMember`,
  `AlreadyMember`, `BadSelection`, `EmptyGroup`, `LastMember`.
- **JSON persistence** — atomic tmp+rename under
  `$XDG_STATE_HOME/sigmaos/pacman-alternatives/` or `--state FILE`.

## CLI

```sh
sigmaos-pacman-alternatives demo
sigmaos-pacman-alternatives --state /tmp/alt.json install /usr/bin/editor /usr/bin/vim 30 \
    --slave /usr/share/man/man1/editor.1 /usr/share/man/man1/vim.1
sigmaos-pacman-alternatives --state /tmp/alt.json show /usr/bin/editor
sigmaos-pacman-alternatives --state /tmp/alt.json manual /usr/bin/editor /usr/bin/nano
sigmaos-pacman-alternatives --state /tmp/alt.json auto /usr/bin/editor
sigmaos-pacman-alternatives --state /tmp/alt.json remove /usr/bin/editor /usr/bin/vim
sigmaos-pacman-alternatives --state /tmp/alt.json list
```

## Honest limits

Database/symlink-*decision* model only — does not create or repoint
actual symlinks on disk. Distinct from `SigmaOS-pacman` (package
wrapper), `SigmaOS-pacman-conf` (pacman.conf), `SigmaOS-update-system`
(rolling updates).

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
