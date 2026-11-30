## Updating dependencies

```
cargo update
cargo check
```




## How to Run
To run the coin flip application:
```bash
cargo run
cargo run --manifest-path rust_coin_flip/Cargo.toml
```

## How to Test
To run the unit tests:
```bash
cargo test --manifest-path rust_coin_flip/Cargo.toml
```





cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings

cargo fmt

cargo install cargo-audit
cargo audit