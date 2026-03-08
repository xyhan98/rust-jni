```shell
cargo new rust --lib

rustup target add x86_64-apple-darwin

cargo build --target x86_64-apple-darwin

cp rust/target/x86_64-apple-darwin/debug/librust.dylib src/main/resources
```