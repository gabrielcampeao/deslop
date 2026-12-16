#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --quiet
cargo build --quiet
./target/debug/deslop check src tests scripts docs examples/landing_clean.html README.md CHANGELOG.md CONTRIBUTING.md SECURITY.md
echo "ci-local: success"
