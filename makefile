main: src/main.rs
	cargo build --release
test: src/main.rs
	cargo build
	cargo run
