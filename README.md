# oneAPI oneDNN Rust -sys bindings

[![Build Status](https://github.com/boydjohnson/onednnl-sys/actions/workflows/ci-intel.yml/badge.svg)](https://github.com/boydjohnson/onednnl-sys/actions/workflows/ci-intel.yml)

high-level bindings at [onednnl-rs](https://github.com/boydjohnson/onednnl-rs)

## oneDNN version

Without the `bindings` feature, `build.rs` runs bindgen against the oneDNN
headers that pkg-config finds, so the bindings always match the installed
library.

With the `bindings` feature, the crate uses the pregenerated files in
`src/bindings/` instead, so it builds without oneDNN headers (for example on
docs.rs). Those files are generated from **oneDNN 3.13.2** (oneAPI 2026.1).
They declare every function in that release, so linking against an older
`libdnnl` fails if you call a function that release does not have. Use
oneDNN 3.13 or newer with the `bindings` feature; `build.rs` prints a warning
when pkg-config finds an older oneDNN.

## build

```bash
source /opt/intel/oneapi/setvars.sh
cargo build
cargo build --all-features
```

## test

```bash
source /opt/intel/oneapi/setvars.sh
cargo test
cargo test --all-features
```

## docs
```bash
source /opt/intel/oneapi/setvars.sh
cargo doc
cargo doc --all-features
```
