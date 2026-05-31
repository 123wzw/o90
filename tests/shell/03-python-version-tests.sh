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
echo "  Python Version Management Tests"
echo "========================================"
echo ""

echo "--- Python Installation ---"

PYTHON_CMD=""
if command -v python3 &> /dev/null; then
    PYTHON_CMD="python3"
elif command -v python &> /dev/null; then
    PYTHON_CMD="python"
fi

if [ -n "$PYTHON_CMD" ]; then
    python_version=$($PYTHON_CMD --version 2>&1 | awk '{print $2}')
    echo -e "${GREEN}[OK]${NC} Python is installed: v$python_version"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Python is not installed"
    FAILED=$((FAILED + 1))
fi

if command -v pip3 &> /dev/null; then
    pip_version=$(pip3 --version 2>&1 | awk '{print $2}')
    echo -e "${GREEN}[OK]${NC} pip3 is installed: v$pip_version"
    PASSED=$((PASSED + 1))
elif command -v pip &> /dev/null; then
    pip_version=$(pip --version 2>&1 | awk '{print $2}')
    echo -e "${GREEN}[OK]${NC} pip is installed: v$pip_version"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} pip not found"
    SKIPPED=$((SKIPPED + 1))
fi

echo ""
echo "--- Version Manager Detection ---"

VERSION_MANAGER=""
if command -v pyenv &> /dev/null; then
    VERSION_MANAGER="pyenv"
    echo -e "${GREEN}[OK]${NC} pyenv is installed"
    PASSED=$((PASSED + 1))
elif command -v conda &> /dev/null; then
    VERSION_MANAGER="conda"
    echo -e "${GREEN}[OK]${NC} conda is installed"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} No Python version manager detected"
    SKIPPED=$((SKIPPED + 4))
fi

if [ -n "$VERSION_MANAGER" ]; then
    echo ""
    echo "--- Version Manager Tests ---"

    echo "1. List installed versions..."
    if [ "$VERSION_MANAGER" = "pyenv" ]; then
        if pyenv versions &> /dev/null; then
            echo -e "${GREEN}[OK]${NC} Successfully listed Python versions via pyenv"
            PASSED=$((PASSED + 1))
        else
            echo -e "${RED}[FAIL]${NC} Failed to list Python versions"
            FAILED=$((FAILED + 1))
        fi
    elif [ "$VERSION_MANAGER" = "conda" ]; then
        if conda env list &> /dev/null; then
            echo -e "${GREEN}[OK]${NC} Successfully listed conda environments"
            PASSED=$((PASSED + 1))
        else
            echo -e "${RED}[FAIL]${NC} Failed to list conda environments"
            FAILED=$((FAILED + 1))
        fi
    fi

    echo "2. Get current version..."
    current_version=$($PYTHON_CMD --version 2>&1 | awk '{print $2}')
    if [ -n "$current_version" ]; then
        echo -e "${GREEN}[OK]${NC} Current Python version: $current_version"
        PASSED=$((PASSED + 1))
    else
        echo -e "${RED}[FAIL]${NC} Failed to get current Python version"
        FAILED=$((FAILED + 1))
    fi

    echo "3. Verify Python executable path..."
    python_path=$(which $PYTHON_CMD)
    if [ -n "$python_path" ]; then
        echo -e "${GREEN}[OK]${NC} Python executable path: $python_path"
        PASSED=$((PASSED + 1))
    else
        echo -e "${RED}[FAIL]${NC} Failed to find Python executable"
        FAILED=$((FAILED + 1))
    fi
fi

echo ""
echo "--- Python Functionality ---"

echo "1. Test Python execution..."
test_output=$($PYTHON_CMD -c "print('DevBox Test')" 2>&1)
if [ "$test_output" = "DevBox Test" ]; then
    echo -e "${GREEN}[OK]${NC} Python execution works correctly"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Python execution failed"
    FAILED=$((FAILED + 1))
fi

echo "2. Test Python version info..."
version_info=$($PYTHON_CMD -c "import sys; print(sys.version_info.major, sys.version_info.minor, sys.version_info.micro)" 2>&1)
if [ -n "$version_info" ]; then
    echo -e "${GREEN}[OK]${NC} Python version info: $version_info"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Failed to get Python version info"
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
    echo -e "${RED}Some Python tests failed.${NC}"
    exit 1
else
    echo -e "${GREEN}All Python tests passed!${NC}"
    exit 0
fi
