#!/bin/bash
set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

PASSED=0
FAILED=0

echo "========================================"
echo "  System Resource Monitoring Tests"
echo "========================================"
echo ""

echo "--- CPU Information ---"

if command -v lscpu &> /dev/null; then
    cpu_model=$(lscpu | grep "Model name" | cut -d: -f2 | xargs)
    cpu_cores=$(lscpu | grep "^CPU(s)" | cut -d: -f2 | xargs)
    echo -e "${GREEN}[OK]${NC} CPU: $cpu_model ($cpu_cores cores)"
    PASSED=$((PASSED + 1))
elif command -v sysctl &> /dev/null; then
    cpu_cores=$(sysctl -n hw.ncpu 2>/dev/null || echo "unknown")
    echo -e "${GREEN}[OK]${NC} CPU cores: $cpu_cores"
    PASSED=$((PASSED + 1))
elif [ -f "/proc/cpuinfo" ]; then
    cpu_cores=$(grep -c ^processor /proc/cpuinfo)
    echo -e "${GREEN}[OK]${NC} CPU cores: $cpu_cores"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} Unable to get CPU info"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- Memory Information ---"

if command -v free &> /dev/null; then
    mem_total=$(free -h | grep Mem | awk '{print $2}')
    mem_used=$(free -h | grep Mem | awk '{print $3}')
    mem_free=$(free -h | grep Mem | awk '{print $4}')
    echo -e "${GREEN}[OK]${NC} Memory: Total=$mem_total, Used=$mem_used, Free=$mem_free"
    PASSED=$((PASSED + 1))
elif command -v sysctl &> /dev/null; then
    mem_total=$(sysctl -n hw.memsize 2>/dev/null || echo "0")
    mem_total_gb=$(echo "scale=2; $mem_total / 1024 / 1024 / 1024" | bc 2>/dev/null || echo "unknown")
    echo -e "${GREEN}[OK]${NC} Total Memory: ${mem_total_gb}GB"
    PASSED=$((PASSED + 1))
elif [ -f "/proc/meminfo" ]; then
    mem_total=$(grep MemTotal /proc/meminfo | awk '{print $2}')
    mem_free=$(grep MemFree /proc/meminfo | awk '{print $2}')
    mem_total_mb=$((mem_total / 1024))
    mem_free_mb=$((mem_free / 1024))
    echo -e "${GREEN}[OK]${NC} Memory: Total=${mem_total_mb}MB, Free=${mem_free_mb}MB"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} Unable to get memory info"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- Disk Information ---"

if command -v df &> /dev/null; then
    echo -e "${GREEN}[OK]${NC} Disk information:"
    df -h | grep -E "^/dev/" | while read -r line; do
        device=$(echo "$line" | awk '{print $1}')
        total=$(echo "$line" | awk '{print $2}')
        used=$(echo "$line" | awk '{print $3}')
        mount=$(echo "$line" | awk '{print $6}')
        echo "     -> $mount: $used / $total ($device)"
    done
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} Unable to get disk info"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- Load Average ---"

if command -v uptime &> /dev/null; then
    load_avg=$(uptime | awk -F'load average: ' '{print $2}')
    echo -e "${GREEN}[OK]${NC} Load Average: $load_avg"
    PASSED=$((PASSED + 1))
elif [ -f "/proc/loadavg" ]; then
    load_avg=$(cat /proc/loadavg | awk '{print $1, $2, $3}')
    echo -e "${GREEN}[OK]${NC} Load Average: $load_avg"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} Unable to get load average"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- Process Information ---"

if command -v ps &> /dev/null; then
    process_count=$(ps aux | wc -l)
    echo -e "${GREEN}[OK]${NC} Running processes: $process_count"
    PASSED=$((PASSED + 1))
else
    echo -e "${YELLOW}[WARN]${NC} Unable to get process info"
    FAILED=$((FAILED + 1))
fi

echo ""
echo "--- Network Information ---"

if command -v hostname &> /dev/null; then
    hostname=$(hostname)
    echo -e "${GREEN}[OK]${NC} Hostname: $hostname"
    PASSED=$((PASSED + 1))
fi

echo ""
echo "========================================"
echo "  Test Summary"
echo "========================================"
echo -e "Passed:  ${GREEN}$PASSED${NC}"
echo -e "Failed:  ${RED}$FAILED${NC}"
echo ""

if [ $FAILED -gt 0 ]; then
    echo -e "${RED}Some system resource tests failed.${NC}"
    exit 1
else
    echo -e "${GREEN}All system resource tests passed!${NC}"
    exit 0
fi
