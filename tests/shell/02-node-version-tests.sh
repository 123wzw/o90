#!/bin/bash
set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

PASSED=0
FAILED=0
SKIPPED=0

echo "========================================"
echo "  Node.js Version Management Tests"
echo "========================================"
echo ""

echo "--- Node.js Installation ---"
if command -v node &> /dev/null; then
    node_version=$(node --version)
    echo -e "${GREEN}[OK]${NC} Node.js is installed: $node_version"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Node.js is not installed"
    FAILED=$((FAILED + 1))
fi

if command -v npm &> /dev/null; then
    npm_version=$(npm --version)
    echo -e "${GREEN}[OK]${NC} npm is installed: v$npm_version"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} npm is not installed"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- Version Manager Detection ---"

VERSION_MANAGER=""
if command -v nvm &> /dev/null; then
    VERSION_MANAGER="nvm"
    echo -e "${GREEN}[OK]${NC} nvm is installed"
    PASSED=$((PASSED + 1))
elif command -v fnm &> /dev/null; then
    VERSION_MANAGER="fnm"
    echo -e "${GREEN}[OK]${NC} fnm is installed"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} No Node version manager detected"
    SKIPPED=$((SKIPPED + 4))
fi

if [ -n "$VERSION_MANAGER" ]; then
    echo ""
    echo "--- Version Manager Tests ---"

    echo "1. List installed versions..."
    if [ "$VERSION_MANAGER" = "nvm" ]; then
        if nvm ls &> /dev/null; then
            echo -e "${GREEN}[OK]${NC} Successfully listed Node versions via nvm"
            PASSED=$((PASSED + 1))
        else
            echo -e "${RED}[FAIL]${NC} Failed to list Node versions"
            FAILED=$((FAILED + 1))
        fi
    elif [ "$VERSION_MANAGER" = "fnm" ]; then
        if fnm list &> /dev/null; then
            echo -e "${GREEN}[OK]${NC} Successfully listed Node versions via fnm"
            PASSED=$((PASSED + 1))
        else
            echo -e "${RED}[FAIL]${NC} Failed to list Node versions"
            FAILED=$((FAILED + 1))
        fi
    fi

    echo "2. Get current version..."
    current_version=$(node --version | sed 's/v//')
    if [ -n "$current_version" ]; then
        echo -e "${GREEN}[OK]${NC} Current Node version: $current_version"
        PASSED=$((PASSED + 1))
    else
        echo -e "${RED}[FAIL]${NC} Failed to get current Node version"
        FAILED=$((FAILED + 1))
    fi

    echo "3. Verify Node executable path..."
    node_path=$(which node)
    if [ -n "$node_path" ]; then
        echo -e "${GREEN}[OK]${NC} Node executable path: $node_path"
        PASSED=$((PASSED + 1))
    else
        echo -e "${RED}[FAIL]${NC} Failed to find Node executable"
        FAILED=$((FAILED + 1))
    fi
fi

echo ""
echo "--- Node.js Functionality ---"

echo "1. Test Node execution..."
test_output=$(node -e "console.log('DevBox Test')" 2>&1)
if [ "$test_output" = "DevBox Test" ]; then
    echo -e "${GREEN}[OK]${NC} Node execution works correctly"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Node execution failed"
    FAILED=$((FAILED + 1))
fi

echo "2. Test npm package management..."
if npm config get prefix &> /dev/null; then
    echo -e "${GREEN}[OK]${NC} npm configuration accessible"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} npm configuration not accessible"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "========================================"
echo "  Test Summary"
echo "========================================"
echo -e "Passed:  ${GREEN}$PASSED${NC}"
echo -e "Failed:  ${RED}$FAILED${NC}"
echo -e "Skipped: ${YELLOW}$SKIPPED${NC}"
echo ""

if [ $FAILED -gt 0 ]; then
    echo -e "${RED}Some Node.js tests failed.${NC}"
    exit 1
else
    echo -e "${GREEN}All Node.js tests passed!${NC}"
    exit 0
fi
