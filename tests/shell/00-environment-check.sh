#!/bin/bash
set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

PASSED=0
FAILED=0
WARNING=0

echo "========================================"
echo "  DevBox Environment Check"
echo "========================================"
echo ""

check_command() {
    local cmd=$1
    local desc=$2
    local required=$3

    if command -v "$cmd" &> /dev/null; then
        version=$($cmd --version 2>/dev/null | head -1)
        echo -e "${GREEN}[OK]${NC} $desc: $version"
        PASSED=$((PASSED + 1))
        return 0
    else
        if [ "$required" = "true" ]; then
            echo -e "${RED}[FAIL]${NC} $desc: Not installed"
            FAILED=$((FAILED + 1))
        else
            echo -e "${YELLOW}[WARN]${NC} $desc: Not installed (optional)"
            WARNING=$((WARNING + 1))
        fi
        return 1
    fi
}

echo "--- Required Development Tools ---"
check_command "node" "Node.js" "true"
check_command "npm" "npm" "true"
check_command "rustc" "Rust" "true"
check_command "cargo" "Cargo" "true"

echo ""
echo "--- Optional Version Managers ---"
check_command "nvm" "nvm (Node Version Manager)" "false"
check_command "fnm" "fnm (Fast Node Manager)" "false"
check_command "pyenv" "pyenv" "false"
check_command "conda" "conda" "false"

echo ""
echo "--- Container Runtime ---"
check_command "docker" "Docker" "false"

echo ""
echo "========================================"
echo "  Test Summary"
echo "========================================"
echo -e "Passed:  ${GREEN}$PASSED${NC}"
echo -e "Failed:  ${RED}$FAILED${NC}"
echo -e "Warning: ${YELLOW}$WARNING${NC}"
echo ""

if [ $FAILED -gt 0 ]; then
    echo -e "${RED}Some required dependencies are missing. Please install them first.${NC}"
    exit 1
else
    echo -e "${GREEN}All required dependencies are installed!${NC}"
    exit 0
fi
