# User Manual

This manual covers how to get _Noct_ up and running locally.

## Compilation

*Requirements:*
 - Linux >= v5.11
 - Stable Rust toolchains: 
 - Stable Rust toolchains: `rustup toolchain install stable`
 - Nightly Rust toolchains: `rustup toolchain install nightly --component rust-src`
 - (if cross-compiling) rustup target: `rustup target add ${ARCH}-unknown-linux-musl`
 - (if cross-compiling) LLVM: (e.g.) `brew install llvm` (on macOS)
 - bpf-linker: `cargo install bpf-linker` (`--no-default-features` on macOS) (or `cargo binstall bpf-linker` to install the binary directly)
 
On Linux:
```shell
 cargo build --package noct --release
 ```
The compiled program `target/release/noct` can be ran or copied to a Linux server or VM and run there.

On MacOS:
```shell
cargo build --package noct --release \
  --target=${ARCH}-unknown-linux-musl \
  --config=target.${ARCH}-unknown-linux-musl.linker=\"rust-lld\"
```

The cross-compiled program `target/${ARCH}-unknown-linux-musl/release/noct` can be
copied to a Linux server or VM and run there.

## Running

The main way of running the application is with the following command (super user privileges are required):

```shell
sudo -E ./noct --cgroup-path=<CGROUP_PATH>
```

By default the application listens on `localhost` port 3000.
Application environment can be specified with the `APP_ENVIRONMENT` environment variable.

Address and port can be specified via the APP_SERVER__IP and APP_SERVER__PORT environment variables respectively. The application can also read environment variables from a `.env` file, however this is only on a dev envirnment (not production).