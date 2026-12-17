# noct

## Prerequisites

1. stable rust toolchains: `rustup toolchain install stable`
1. nightly rust toolchains: `rustup toolchain install nightly --component rust-src`
1. (if cross-compiling) rustup target: `rustup target add ${ARCH}-unknown-linux-musl`
1. (if cross-compiling) LLVM: (e.g.) `brew install llvm` (on macOS)
1. bpf-linker: `cargo install bpf-linker` (`--no-default-features` on macOS) (or `cargo binstall bpf-linker` to install the binary directly)

## Build & Run

Use `cargo build`, `cargo check`, etc. as normal. Run the program with:

```shell
cargo run --release -- --cgroup-path=<CGROUP_PATH>
```

Cargo build scripts are used to automatically build the eBPF correctly and include it in the program.

## Documentation

For building code documentation run:

```shell
cargo doc --no-deps --workspace --exclude noct-ebpf
```

## Testing

`cargo test` will run eBPF related tests, which require _sudo_ privileges.
To run other userspace tests, that don't require privileges, run `cargo test-userspace`.

## Cross-compiling on macOS

Cross compilation should work on both Intel and Apple Silicon Macs.

```shell
cargo build --package noct --release \
  --target=${ARCH}-unknown-linux-musl \
  --config=target.${ARCH}-unknown-linux-musl.linker=\"rust-lld\"
```
The cross-compiled program `target/${ARCH}-unknown-linux-musl/release/noct` can be
copied to a Linux server or VM and run there.

## Project Structure

Distinct parts of the project are separated into separate crates:

```
.
├── common // Structures in common between userspace and the eBPF programs
├── config // Defines the `Config` struct and handles building the configuration from environment-specific TOML files and environment variables
├── ebpf   // The eBPF programs to be loaded in the kernel
├── macros // Contains utility macros
├── models // Encapsulates entity definitions and related code
├── noct   // Entry-point of the app as well as eBPF related logic
└── web    // The web interface as well as tests for it
```

## License

With the exception of eBPF code, this project is distributed under the terms
of either the [MIT license] or the [Apache License] (version 2.0), at your
option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.

### eBPF

All eBPF code (`ebpf`) is distributed under the terms of the
[GNU General Public License, Version 2].

[Apache license]: LICENSE-APACHE
[MIT license]: LICENSE-MIT
[GNU General Public License, Version 2]: LICENSE-GPL2
