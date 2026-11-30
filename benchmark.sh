#!/bin/sh
BIN="$1"

cargo build --release --bin "$BIN" && \
hyperfine -w 5 -N "./target/release/$BIN"

