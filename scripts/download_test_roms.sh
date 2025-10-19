#!/usr/bin/env bash
set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Base directory
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
TEST_ROMS_DIR="$PROJECT_ROOT/test_roms"

echo -e "${GREEN}GameBoy Test ROM Downloader${NC}"
echo "================================"
echo ""

# Create test_roms directory structure
mkdir -p "$TEST_ROMS_DIR"/{blargg,mooneye,misc}

# Function to download a file if it doesn't exist
download_if_missing() {
    local url="$1"
    local output_path="$2"
    local name="$3"

    if [ -f "$output_path" ]; then
        echo -e "${YELLOW}⏭  Skipping${NC} $name (already exists)"
        return 0
    fi

    echo -e "${GREEN}⬇  Downloading${NC} $name..."
    if curl -L -f -o "$output_path" "$url" 2>/dev/null; then
        echo -e "${GREEN}✓  Downloaded${NC} $name"
        return 0
    else
        echo -e "${RED}✗  Failed${NC} to download $name"
        return 1
    fi
}

# Function to extract zip if needed
extract_zip() {
    local zip_path="$1"
    local output_dir="$2"
    local name="$3"

    if [ -f "$zip_path" ]; then
        echo -e "${GREEN}📦 Extracting${NC} $name..."
        unzip -q -o "$zip_path" -d "$output_dir"
        rm "$zip_path"
        echo -e "${GREEN}✓  Extracted${NC} $name"
    fi
}

echo "Downloading Blargg's Test ROMs..."
echo "-----------------------------------"

# Blargg's CPU instruction tests
download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/cpu_instrs.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs.gb" \
    "Blargg CPU Instructions (All)"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/01-special.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_01_special.gb" \
    "Blargg CPU Instructions 01 - Special"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/02-interrupts.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_02_interrupts.gb" \
    "Blargg CPU Instructions 02 - Interrupts"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/03-op%20sp%2Chl.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_03_op_sp_hl.gb" \
    "Blargg CPU Instructions 03 - OP SP,HL"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/04-op%20r%2Cimm.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_04_op_r_imm.gb" \
    "Blargg CPU Instructions 04 - OP R,IMM"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/05-op%20rp.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_05_op_rp.gb" \
    "Blargg CPU Instructions 05 - OP RP"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/06-ld%20r%2Cr.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_06_ld_r_r.gb" \
    "Blargg CPU Instructions 06 - LD R,R"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/07-jr%2Cjp%2Ccall%2Cret%2Crst.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_07_jr_jp_call_ret_rst.gb" \
    "Blargg CPU Instructions 07 - JR,JP,CALL,RET,RST"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/08-misc%20instrs.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_08_misc.gb" \
    "Blargg CPU Instructions 08 - Misc"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/09-op%20r%2Cr.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_09_op_r_r.gb" \
    "Blargg CPU Instructions 09 - OP R,R"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/10-bit%20ops.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_10_bit_ops.gb" \
    "Blargg CPU Instructions 10 - Bit Ops"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/cpu_instrs/individual/11-op%20a%2C%28hl%29.gb" \
    "$TEST_ROMS_DIR/blargg/cpu_instrs_11_op_a_hl.gb" \
    "Blargg CPU Instructions 11 - OP A,(HL)"

# Instruction timing tests
download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/instr_timing/instr_timing.gb" \
    "$TEST_ROMS_DIR/blargg/instr_timing.gb" \
    "Blargg Instruction Timing"

# Memory timing tests
download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/mem_timing/mem_timing.gb" \
    "$TEST_ROMS_DIR/blargg/mem_timing.gb" \
    "Blargg Memory Timing"

download_if_missing \
    "https://github.com/retrio/gb-test-roms/raw/master/mem_timing-2/mem_timing.gb" \
    "$TEST_ROMS_DIR/blargg/mem_timing_2.gb" \
    "Blargg Memory Timing 2"

echo ""
echo "Downloading Graphics Test ROMs..."
echo "-----------------------------------"

# dmg-acid2 - PPU rendering accuracy test
download_if_missing \
    "https://github.com/mattcurrie/dmg-acid2/releases/download/v1.0/dmg-acid2.gb" \
    "$TEST_ROMS_DIR/misc/dmg-acid2.gb" \
    "dmg-acid2 (PPU rendering test)"

echo ""
echo "Downloading Mooneye Test ROMs..."
echo "-----------------------------------"

# Mooneye pre-built ROMs are available at https://gekkio.fi/files/mooneye-test-suite/
# These are the acceptance tests that should pass on DMG hardware

# Download the latest release archive (as of 2024-09-26)
MOONEYE_URL="https://gekkio.fi/files/mooneye-test-suite/mts-20240926-1737-443f6e1/mts-20240926-1737-443f6e1.tar.xz"
MOONEYE_ARCHIVE="$TEST_ROMS_DIR/mooneye_latest.tar.xz"

if [ -f "$MOONEYE_ARCHIVE" ]; then
    echo -e "${YELLOW}⏭  Skipping${NC} Mooneye archive (already exists)"
else
    echo -e "${GREEN}⬇  Downloading${NC} Mooneye Test Suite archive..."
    if curl -L -f -o "$MOONEYE_ARCHIVE" "$MOONEYE_URL" 2>/dev/null; then
        echo -e "${GREEN}✓  Downloaded${NC} Mooneye Test Suite"
    else
        echo -e "${RED}✗  Failed${NC} to download Mooneye Test Suite"
        echo -e "${YELLOW}ℹ  You can manually download from: https://gekkio.fi/files/mooneye-test-suite/${NC}"
    fi
fi

# Extract if archive exists
if [ -f "$MOONEYE_ARCHIVE" ]; then
    echo -e "${GREEN}📦 Extracting${NC} Mooneye Test Suite..."
    tar -xf "$MOONEYE_ARCHIVE" -C "$TEST_ROMS_DIR/mooneye" --strip-components=1 2>/dev/null || {
        echo -e "${YELLOW}ℹ  Extraction may require xz utils. Install with: brew install xz${NC}"
    }

    # Count extracted files
    ROM_COUNT=$(find "$TEST_ROMS_DIR/mooneye" -name "*.gb" 2>/dev/null | wc -l | tr -d ' ')
    if [ "$ROM_COUNT" -gt 0 ]; then
        echo -e "${GREEN}✓  Extracted${NC} $ROM_COUNT Mooneye test ROMs"
        rm "$MOONEYE_ARCHIVE"
    else
        echo -e "${YELLOW}ℹ  No ROMs extracted. Archive may need manual extraction.${NC}"
    fi
fi

echo ""
echo "-----------------------------------"
echo -e "${GREEN}✓  Test ROM download complete!${NC}"
echo ""
echo "Downloaded ROMs are located in:"
echo "  $TEST_ROMS_DIR"
echo ""
echo "To run tests:"
echo "  cargo test --package gb-core --test test_blargg"
echo "  cargo test -- --ignored  # Run WIP tests"
echo ""
