# rust-journey

Sahil's path from zero to shipping production Rust. One Cargo workspace holds every exercise and project.

## Layout

```
rust-journey/
├── Cargo.toml            workspace root: members, shared lints
├── rust-toolchain.toml   pins stable Rust + components for this repo
├── rustfmt.toml          formatting rules
├── clippy.toml           lint config (unwrap allowed only in tests)
├── .cargo/config.toml    aliases: cargo lint | cargo t | cargo m1
├── .github/workflows/    CI: fmt + clippy + tests on every push
├── .vscode/              editor settings + recommended extensions
├── setup/                one-shot machine setup + verify script
├── scripts/check.sh      run exactly what CI runs, before pushing
├── exercises/            one crate per module, todo!() stubs + tests
└── projects/             one crate per project, each with a SPEC.md
```

## First run

```bash
bash setup/setup-macos-linux.sh      # Windows: setup\setup-windows.ps1
bash setup/verify.sh
cargo m1                              # Module 1 tests: all fail until you solve them
```

## Daily commands

| Command | What it does |
| --- | --- |
| `cargo m1` | Run Module 1 tests |
| `cargo m1 ex05` | Run only exercise 05's tests |
| `bacon test -- -p m01-basics` | Re-run tests every time you save |
| `cargo lint` | Clippy with warnings as errors |
| `cargo fmt` | Format everything |
| `bash scripts/check.sh` | Everything CI checks |
| `rustc --explain E0382` | Long explanation of any compiler error |
| `cargo doc --open` | Docs for your code and every dependency, offline |
