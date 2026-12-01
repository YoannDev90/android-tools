# Contributing

If you are an AI agent, read and follow [AGENTS.md](AGENTS.md) first.

## Build

```bash
cargo build --release
cargo test --workspace --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
```

## Code generation

`index.json`, `README.md`, `stats.json` and the bundled installers
(`install/install.sh`, `install/install.ps1`) are generated — edit the
sources, then:

```bash
python3 scripts/generate_index.py     # .METADATA.toml -> index.json
python3 scripts/generate_readme.py    # index.json -> README.md
python3 scripts/generate_installs.py  # install/src -> install/install.{sh,ps1}
python3 scripts/generate_stats.py     # GitHub + crates.io -> stats.json
```

`.METADATA.toml` lives at the root of each tool directory and holds the
tool description, tags, requirements and dependency metadata.

CI (`.github/workflows/ci.yml`) runs fmt/clippy/test and fails when these
generated files are out of date with their sources, including the
installers. Only `generate_stats.py` reaches the network, so it runs on
its own schedule (`.github/workflows/stats.yml`) instead of in CI.
