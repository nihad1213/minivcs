#!/bin/bash

set -e

echo "Building MiniVCS..."

cargo build --release

mkdir -p "$HOME/.local/bin"

cp target/release/minivcs "$HOME/.local/bin/mvcs"

echo "MiniVCS installed successfully!"
echo "You can now use: mvcs"