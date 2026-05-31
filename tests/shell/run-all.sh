#!/bin/bash

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LOG_FILE="$SCRIPT_DIR/test-results-$(date +%Y%m%d-%H%M%S).log"

TOTAL_PASSED=0
TOTAL_FAILED=0
TOTAL_SKIPPED=0

echo ""
echo "╔══════════════════════════════════════════════════════════════╗"
echo "║              DevBox Full Test Suite                         ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo ""
echo "Test logs will be saved to: $LOG_FILE"
echo ""

exec > >(tee -a "$LOG_FILE") 2>&1

echo "Test started at: $(date)"
echo "========================================"
echo ""

TESTS=(
    "00-environment-check.sh:Environment Check"
    "01-docker-tests.sh:Docker Tests"
    "02-node-version-tests.sh:Node.js Tests"
    "03-python-version-tests.sh:Python Tests"
    "04-system-resource-tests.sh:System Resource Tests"
    "05-build-tests.sh:Build Tests"
)

for test_info in "${TESTS[@]}"; do
    script="${test_info%%:*}"
    name="${test_info##*:}"
    script_path="$SCRIPT_DIR/$script"
    
    if [ -f "$script_path" ]; then
        chmod +x "$script_path"
        
        echo "╔══════════════════════════════════════════════════════════════╗"
        echo "║  Running: $name"
        echo "╚══════════════════════════════════════════════════════════════╝"
        echo ""
        
        if bash "$script_path"; then
            result="PASSED"
            TOTAL_PASSED=$((TOTAL_PASSED + 1))
        else
            exit_code=$?
            if [ $exit_code -eq 1 ]; then
                result="FAILED"
                TOTAL_FAILED=$((TOTAL_FAILED + 1))
            else
                result="SKIPPED"
                TOTAL_SKIPPED=$((TOTAL_SKIPPED + 1))
            fi
        fi
        
        echo ""
        echo -e "Result: ${!result}$result${NC}"
        echo ""
        echo "──────────────────────────────────────────────────────────────"
        echo ""
    else
        echo -e "${YELLOW}[SKIP]${NC} $script not found, skipping..."
        TOTAL_SKIPPED=$((TOTAL_SKIPPED + 1))
    fi
done

echo ""
echo "╔══════════════════════════════════════════════════════════════╗"
echo "║                     Final Test Summary                       ║"
echo "╠══════════════════════════════════════════════════════════════╣"
echo "║                                                              ║"
printf "║  %-18s: ${GREEN}%d${NC}                                  ║\n" "Total Test Suites" "${#TESTS[@]}"
printf "║  %-18s: ${GREEN}%d${NC}                                  ║\n" "Passed" "$TOTAL_PASSED"
printf "║  %-18s: ${RED}%d${NC}                                  ║\n" "Failed" "$TOTAL_FAILED"
printf "║  %-18s: ${YELLOW}%d${NC}                                  ║\n" "Skipped" "$TOTAL_SKIPPED"
echo "║                                                              ║"

if [ $TOTAL_FAILED -eq 0 ]; then
    echo "║  ${GREEN}All tests passed! Ready for development!${NC}                  ║"
else
    echo "║  ${RED}Some tests failed. Please review the output above.${NC}         ║"
fi

echo "║                                                              ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo ""
echo "Test completed at: $(date)"
echo "Log file: $LOG_FILE"
echo ""

if [ $TOTAL_FAILED -eq 0 ]; then
    exit 0
else
    exit 1
fi
