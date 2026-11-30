# Contributing

Issues and pull requests are welcome: a bug, a device that shows an activity in its own way, a missing
platform behavior, a fix in the docs. For a change of the public API or of the JSON contract, open an issue
first, so the design is agreed before the code.

## Setting up

The reproducible shell pins Rust and `cargo-llvm-cov`, and turns on the repository's git hooks:

```sh
nix develop          # or `direnv allow` once
```

Without Nix, install the toolchain that `rust-toolchain.toml` names and `cargo-llvm-cov`, then turn the hooks on
once:

```sh
git config core.hooksPath .githooks
```

The hooks run `cargo fmt` on a commit's Rust code and refuse a push that CI's format check would refuse.

## Before a pull request

```sh
cargo test --locked --workspace --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo llvm-cov --locked --workspace --all-features --summary-only --fail-under-lines 80
bash tools/check-requirements.sh
bash tests/release/run.sh
bash tests/ci/run.sh
```

CI runs these on a pull request, the Android build of the backend and the push entry, the server-only build,
and the MSRV (Rust 1.90). A pull request from a fork runs with a read-only token and no secrets, and never
releases. A first contribution waits for a maintainer to approve its run.

## How a change is made

1. **The requirement first.** [docs/requirements.md](docs/requirements.md) lists each requirement under an id
   (`REQ-A-035`) and the test that is its evidence. A change of behavior changes or adds its row. A feature has
   its design under `docs/design/<feature>/`.
2. **The test first, seen failing.** Write the test of the row, named after it
   (`req_a_035_...`), run it, and see it fail for the reason you expect.
3. **Then the code**, until the test passes. `tools/check-requirements.sh` checks that every row has its test.
   `unwrap` and `expect` belong in tests only; clippy refuses them elsewhere.
4. **The README** shows a new interface in a short snippet, in the form of the ones around it. A claim about a
   device says which device, which version and which engine version it was seen with.

The engines, [activitykit](https://crates.io/crates/activitykit) and [liveupdate](https://crates.io/crates/liveupdate),
draw the activity. A change of what a device draws usually belongs there; this crate carries every interface they
offer through one contract. Behavior that only a device shows is measured on that device: say in the pull request
what you ran it on.

## Commits

Commit subjects follow [Conventional Commits](https://www.conventionalcommits.org/). The type decides the next
release:

| Type | Release |
| --- | --- |
| `feat` | Minor |
| `fix`, `perf`, `refactor`, `docs`, `revert` | Patch |
| `test`, `ci`, `chore`, `build`, `style` | None |

A breaking change is agreed in an issue first, and a maintainer releases it by hand. Once a merge to `main`
passes CI, a commit of a releasing type releases the crate (README, "Releases").

## License

Unless you say otherwise, a contribution you submit is dual-licensed under [MIT](LICENSE-MIT) and
[Apache-2.0](LICENSE-APACHE), as the project is, without any additional terms or conditions.

## Conduct and security

Everyone who takes part follows the [code of conduct](CODE_OF_CONDUCT.md). A vulnerability is reported privately,
as [SECURITY.md](SECURITY.md) says, not in an issue.
