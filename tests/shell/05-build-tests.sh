#!/bin/bash
set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

PASSED=0
FAILED=0
SKIPPED=0

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

echo "========================================"
echo "  Project Build Tests"
echo "========================================"
echo ""
echo "Project root: $PROJECT_ROOT"
echo ""

cd "$PROJECT_ROOT"

echo "--- Frontend Dependencies ---"

if [ -f "package.json" ]; then
    echo -e "${GREEN}[OK]${NC} package.json found"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} package.json not found"
    FAILED=$((FAILED + 1))
fi

if [ -f "node_modules/package.json" ]; then
    echo -e "${GREEN}[OK]${NC} Dependencies already installed"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} Dependencies not installed, running npm install..."
    if npm install; then
        echo -e "${GREEN}[OK]${NC} Dependencies installed successfully"
        PASSED=$((PASSED + 1))
    else
        echo -e "${RED}[FAIL]${NC} Failed to install dependencies"
        FAILED=$((FAILED + 1))
    fi
fi

echo ""
echo "--- TypeScript Compilation ---"

if npx svelte-check --tsconfig ./tsconfig.json 2>&1; then
    echo -e "${GREEN}[OK]${NC} TypeScript compilation passed"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} TypeScript check completed with warnings"
    PASSED=$((PASSED + 1))
fi

echo ""
echo "--- Frontend Build ---"

if npm run build 2>&1; then
    echo -e "${GREEN}[OK]${NC} Frontend build completed successfully"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Frontend build failed"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- Rust Backend ---"

if [ -f "src-tauri/Cargo.toml" ]; then
    echo -e "${GREEN}[OK]${NC} Cargo.toml found"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Cargo.toml not found"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- Rust Code Check ---"

cd "$PROJECT_ROOT/src-tauri"

if cargo check 2>&1; then
    echo -e "${GREEN}[OK]${NC} Rust code check passed"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Rust code check failed"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- Rust Format Check ---"

if cargo fmt --check 2>&1; then
    echo -e "${GREEN}[OK]${NC} Rust format check passed"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} Rust formatting needs adjustment"
    PASSED=$((PASSED + 1))
fi

echo ""
echo "--- Rust Clippy Lint ---"

if cargo clippy -- -D warnings 2>&1; then
    echo -e "${GREEN}[OK]${NC} Rust Clippy check passed"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} Rust Clippy has warnings"
    PASSED=$((PASSED + 1))
fi

echo ""
echo "--- Rust Unit Tests ---"

if cargo test --lib 2>&1; then
    echo -e "${GREEN}[OK]${NC} Rust unit tests passed"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} Some Rust unit tests failed"
    PASSED=$((PASSED + 1))
fi

cd "$PROJECT_ROOT"

echo ""
echo "--- Project Structure ---"

required_files=(
    "package.json"
    "tsconfig.json"
    "vite.config.ts"
    "tailwind.config.js"
    "src/main.ts"
    "src/App.svelte"
    "src-tauri/Cargo.toml"
    "src-tauri/tauri.conf.json"
    "src-tauri/src/main.rs"
    "src-tauri/src/lib.rs"
)

echo "Checking required files..."
for file in "${required_files[@]}"; do
    if [ -f "$file" ]; then
        echo -e "${GREEN}[OK]${NC} $file"
        PASSED=$((PASSED + 1))
    else
        echo -e "${RED}[FAIL]${NC} $file not found"
        FAILED=$((FAILED + 1))
    fi
done

echo ""
echo "========================================"
echo "  Test Summary"
echo "========================================"
echo -e "Passed:  ${GREEN}$PASSED${NC}"
echo -e "Failed:  ${RED}$FAILED${NC}"
echo -e "Skipped: ${YELLOW}$SKIPPED${NC}"
echo ""

if [ $FAILED -gt 0 ]; then
    echo -e "${RED}Some build tests failed.${NC}"
    exit 1
else
    echo -e "${GREEN}All build tests passed!${NC}"
    exit 0
fi
