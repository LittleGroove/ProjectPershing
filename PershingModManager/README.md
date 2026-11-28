# Pershing Mod Manager

A mod manager for R.U.S.E. (Eugen Systems, 2010). Stack several mods on the
game in the order you choose, take them off again, and turn any modified DAT
file into an rmod file.

**Status:** early development. Nothing usable yet.

Runs on Windows, Linux and macOS, on x64 and ARM64.

## Building

You need [rustup](https://rustup.rs) and git, plus:

- **Windows:** Visual Studio 2022 Build Tools with *Desktop development with
  C++*
- **Linux:** `build-essential` and `pkg-config` (or your distro's equivalent)
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)

Then, in this folder:

```sh
rustup toolchain install   # installs the Rust version pinned in rust-toolchain.toml
cargo build --release
```

The program is written to `target/release/pershing-mod-manager`
(`pershing-mod-manager.exe` on Windows). Run the tests with `cargo test`.

## Layout

```text
src/              the program
```

## Licence

Not chosen yet.

## Trademarks

Not affiliated with BNY Pershing, Ferretti Group / Pershing Yachts, or any game
publisher.
