# imgmini

A image shrinker for the command line, written in rust

## Cross-compile for all platforms (optional)

```bash
# Install targets
rustup target add x86_64-unknown-linux-gnu
rustup target add x86_64-pc-windows-gnu
rustup target add x86_64-apple-darwin
rustup target add aarch64-apple-darwin   # Apple Silicon

# Build for each
cargo build --release --target x86_64-unknown-linux-gnu
cargo build --release --target x86_64-pc-windows-gnu
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
```

> Tip: For Windows cross-compilation from Linux, install `mingw-w64`.
