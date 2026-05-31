#!/bin/bash
set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

PASSED=0
FAILED=0
SKIPPED=0

TEST_CONTAINER="devbox-test-$(date +%s)"

echo "========================================"
echo "  Docker Functionality Tests"
echo "========================================"
echo ""

if ! command -v docker &> /dev/null; then
    echo -e "${YELLOW}[SKIP]${NC} Docker not installed, skipping Docker tests"
    SKIPPED=$((SKIPPED + 6))
    echo ""
    echo -e "Passed:  ${GREEN}$PASSED${NC}"
    echo -e "Failed:  ${RED}$FAILED${NC}"
    echo -e "Skipped: ${YELLOW}$SKIPPED${NC}"
    exit 0
fi

if ! docker info &> /dev/null; then
    echo -e "${YELLOW}[SKIP]${NC} Docker not running, skipping Docker tests"
    SKIPPED=$((SKIPPED + 6))
    echo ""
    echo -e "Passed:  ${GREEN}$PASSED${NC}"
    echo -e "Failed:  ${RED}$FAILED${NC}"
    echo -e "Skipped: ${YELLOW}$SKIPPED${NC}"
    exit 0
fi

echo "--- Docker Daemon Check ---"
if docker version &> /dev/null; then
    echo -e "${GREEN}[OK]${NC} Docker daemon is running"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Docker daemon is not responding"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- Container Operations ---"

echo "1. List containers..."
if docker ps -a &> /dev/null; then
    echo -e "${GREEN}[OK]${NC} Successfully listed containers"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Failed to list containers"
    FAILED=$((FAILED + 1))
fi

echo "2. Pull test image (alpine)..."
if docker pull alpine:latest &> /dev/null; then
    echo -e "${GREEN}[OK]${NC} Successfully pulled alpine image"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Failed to pull alpine image"
    FAILED=$((FAILED + 1))
fi

echo "3. Create test container..."
if docker create --name "$TEST_CONTAINER" alpine:latest sleep 30 &> /dev/null; then
    echo -e "${GREEN}[OK]${NC} Successfully created test container: $TEST_CONTAINER"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Failed to create test container"
    FAILED=$((FAILED + 1))
fi

echo "4. Start test container..."
if docker start "$TEST_CONTAINER" &> /dev/null; then
    echo -e "${GREEN}[OK]${NC} Successfully started test container"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Failed to start test container"
    FAILED=$((FAILED + 1))
fi

echo "5. Get container stats..."
sleep 2
if docker stats --no-stream "$TEST_CONTAINER" &> /dev/null; then
    echo -e "${GREEN}[OK]${NC} Successfully retrieved container stats"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Failed to get container stats"
    FAILED=$((FAILED + 1))
fi

echo "6. Cleanup test container..."
if docker rm -f "$TEST_CONTAINER" &> /dev/null; then
    echo -e "${GREEN}[OK]${NC} Successfully cleaned up test container"
    PASSED=$((PASSED + 1))
else
    echo -e "${RED}[FAIL]${NC} Failed to cleanup test container"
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
    echo -e "${RED}Some Docker tests failed.${NC}"
    exit 1
else
    echo -e "${GREEN}All Docker tests passed!${NC}"
    exit 0
fi
