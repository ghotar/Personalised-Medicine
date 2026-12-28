#!/usr/bin/env bash
# install-and-run.sh
# Standard Unix-style setup for Personalised-Medicine
# Clones the repo, installs Rust if needed, builds all crates, and runs them.

set -euo pipefail

REPO_URL="https://github.com/ghotar/Personalised-Medicine.git"
INSTALL_DIR="${INSTALL_DIR:-$HOME/Personalised-Medicine}"

echo "=== Personalised-Medicine install-and-run ==="

# 1. Install Rust if cargo is missing
if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust not found. Installing via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    # shellcheck source=/dev/null
    source "$HOME/.cargo/env"
else
    echo "Rust already installed: $(rustc --version)"
fi

# 2. Clone or update the repository
if [ -d "$INSTALL_DIR/.git" ]; then
    echo "Repository already present at $INSTALL_DIR — pulling latest..."
    git -C "$INSTALL_DIR" pull --ff-only
else
    echo "Cloning $REPO_URL into $INSTALL_DIR..."
    git clone "$REPO_URL" "$INSTALL_DIR"
fi

cd "$INSTALL_DIR"

# 3. Build all crates
echo "=== Building all crates ==="
for crate in loaders e2e-smoke smoke-test known_therapeutics lisp_generators lisp_engine shared_pool; do
    if [ -f "$crate/Cargo.toml" ]; then
        echo "--- Building $crate ---"
        (cd "$crate" && cargo build --release)
    fi
done

# 4. Run the main executables
echo "=== Running crates ==="

echo "----- loaders -----"
(cd loaders && cargo run --release) || true

echo "----- known_therapeutics -----"
(cd known_therapeutics && cargo run --release) || true

echo "----- lisp_generators -----"
(cd lisp_generators && cargo run --release) || true

echo "----- e2e-smoke -----"
(cd e2e-smoke && cargo run --release) || true

echo "----- smoke-test -----"
(cd smoke-test && cargo run --release) || true

echo "----- lisp_engine (100 generations) -----"
(cd lisp_engine && cargo run --release) || true

echo "=== Done ==="
echo "Logs and outputs:"
echo "  lisp_engine/runs/"
echo "  any FASTA files written by the smoke tests"
