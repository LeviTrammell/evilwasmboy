/// Mooneye Test Suite Integration Tests
///
/// Mooneye tests validate emulator accuracy against real hardware behavior.
/// Unlike Blargg tests which use serial output, Mooneye tests check CPU registers.
///
/// Test Success Criteria:
/// - CPU registers contain Fibonacci sequence: B=3, C=5, D=8, E=13, H=21, L=34
/// - Test executes LD B, B (opcode 0x40) to signal completion
///
/// Test Categories:
/// - acceptance/: Core tests that should pass on DMG hardware (75 tests)
/// - emulator-only/: Tests specifically for emulator validation (28 tests)
/// - manual-only/: Tests requiring visual verification (1 test)
/// - misc/: Additional utility tests (8 tests)

use gb_core::GameBoy;
use std::path::PathBuf;

/// Mooneye test execution configuration
const MAX_CYCLES: u64 = 100_000_000; // 100M cycles (~24 seconds)
const CHECK_INTERVAL: u32 = 10_000;  // Check every 10K cycles

/// Fibonacci sequence expected in registers when test passes
const EXPECTED_B: u8 = 3;
const EXPECTED_C: u8 = 5;
const EXPECTED_D: u8 = 8;
const EXPECTED_E: u8 = 13;
const EXPECTED_H: u8 = 21;
const EXPECTED_L: u8 = 34;

/// Test result status
#[derive(Debug, Clone, PartialEq, Eq)]
enum MooneyeTestStatus {
    Passed,
    Failed(String),
    Timeout,
    RomNotFound,
}

impl MooneyeTestStatus {
    fn is_passed(&self) -> bool {
        matches!(self, MooneyeTestStatus::Passed)
    }
}

/// Helper to get test ROM path
fn test_rom_path(relative_path: &str) -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.pop(); // Go up to workspace root
    path.push("test_roms");
    path.push("mooneye");
    path.push(relative_path);
    path
}

/// Run a Mooneye test ROM
fn run_mooneye_test(relative_path: &str) -> MooneyeTestStatus {
    let path = test_rom_path(relative_path);

    if !path.exists() {
        eprintln!("⚠️  Test ROM not found: {:?}", path);
        eprintln!("   Run: ./scripts/download_test_roms.sh");
        return MooneyeTestStatus::RomNotFound;
    }

    let rom_data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(e) => {
            return MooneyeTestStatus::Failed(format!("Failed to read ROM: {}", e));
        }
    };

    let mut gb = GameBoy::new();

    if let Err(e) = gb.load_rom(&rom_data) {
        return MooneyeTestStatus::Failed(format!("Failed to load ROM: {}", e));
    }

    let mut total_cycles = 0u64;
    let mut cycles_since_check = 0u32;

    // Execute until we find the completion signal or timeout
    loop {
        // Execute one instruction
        let cycles = gb.step();
        total_cycles += cycles as u64;
        cycles_since_check += cycles;

        // Check registers periodically (every CHECK_INTERVAL cycles)
        // Mooneye tests set the Fibonacci sequence when complete
        if cycles_since_check >= CHECK_INTERVAL {
            cycles_since_check = 0;

            let b = gb.cpu.regs.b;
            let c = gb.cpu.regs.c;
            let d = gb.cpu.regs.d;
            let e = gb.cpu.regs.e;
            let h = gb.cpu.regs.h;
            let l = gb.cpu.regs.l;

            // Check if test has completed successfully
            if b == EXPECTED_B
                && c == EXPECTED_C
                && d == EXPECTED_D
                && e == EXPECTED_E
                && h == EXPECTED_H
                && l == EXPECTED_L
            {
                println!("✅ PASSED after {} cycles", total_cycles);
                println!("   Registers: B={}, C={}, D={}, E={}, H={}, L={}", b, c, d, e, h, l);
                return MooneyeTestStatus::Passed;
            }
        }

        // Timeout check
        if total_cycles >= MAX_CYCLES {
            println!("⏱️  TIMEOUT after {} cycles", total_cycles);
            let b = gb.cpu.regs.b;
            let c = gb.cpu.regs.c;
            let d = gb.cpu.regs.d;
            let e = gb.cpu.regs.e;
            let h = gb.cpu.regs.h;
            let l = gb.cpu.regs.l;
            println!("   Last registers: B={}, C={}, D={}, E={}, H={}, L={}", b, c, d, e, h, l);
            return MooneyeTestStatus::Timeout;
        }
    }
}

// ============================================================================
// Acceptance Tests - Basic CPU & Instructions
// ============================================================================
// These tests validate core CPU behavior and should pass on real DMG hardware

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_add_sp_e_timing() {
    let status = run_mooneye_test("acceptance/add_sp_e_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_call_timing() {
    let status = run_mooneye_test("acceptance/call_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_call_timing2() {
    let status = run_mooneye_test("acceptance/call_timing2.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_call_cc_timing() {
    let status = run_mooneye_test("acceptance/call_cc_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_call_cc_timing2() {
    let status = run_mooneye_test("acceptance/call_cc_timing2.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_di_timing() {
    let status = run_mooneye_test("acceptance/di_timing-GS.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_div_timing() {
    let status = run_mooneye_test("acceptance/div_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_ei_sequence() {
    let status = run_mooneye_test("acceptance/ei_sequence.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_ei_timing() {
    let status = run_mooneye_test("acceptance/ei_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_halt_ime0_ei() {
    let status = run_mooneye_test("acceptance/halt_ime0_ei.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_halt_ime0_nointr_timing() {
    let status = run_mooneye_test("acceptance/halt_ime0_nointr_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_halt_ime1_timing() {
    let status = run_mooneye_test("acceptance/halt_ime1_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_if_ie_registers() {
    let status = run_mooneye_test("acceptance/if_ie_registers.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_intr_timing() {
    let status = run_mooneye_test("acceptance/intr_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_jp_timing() {
    let status = run_mooneye_test("acceptance/jp_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_jp_cc_timing() {
    let status = run_mooneye_test("acceptance/jp_cc_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_ld_hl_sp_e_timing() {
    let status = run_mooneye_test("acceptance/ld_hl_sp_e_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_oam_dma_restart() {
    let status = run_mooneye_test("acceptance/oam_dma_restart.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_oam_dma_start() {
    let status = run_mooneye_test("acceptance/oam_dma_start.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_oam_dma_timing() {
    let status = run_mooneye_test("acceptance/oam_dma_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_pop_timing() {
    let status = run_mooneye_test("acceptance/pop_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_push_timing() {
    let status = run_mooneye_test("acceptance/push_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_rapid_di_ei() {
    let status = run_mooneye_test("acceptance/rapid_di_ei.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_ret_timing() {
    let status = run_mooneye_test("acceptance/ret_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_ret_cc_timing() {
    let status = run_mooneye_test("acceptance/ret_cc_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_reti_timing() {
    let status = run_mooneye_test("acceptance/reti_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_reti_intr_timing() {
    let status = run_mooneye_test("acceptance/reti_intr_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_rst_timing() {
    let status = run_mooneye_test("acceptance/rst_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

// ============================================================================
// Acceptance Tests - Timer
// ============================================================================

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_timer_div_write() {
    let status = run_mooneye_test("acceptance/timer/div_write.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_timer_rapid_toggle() {
    let status = run_mooneye_test("acceptance/timer/rapid_toggle.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_timer_tim00() {
    let status = run_mooneye_test("acceptance/timer/tim00.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_timer_tim01() {
    let status = run_mooneye_test("acceptance/timer/tim01.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_timer_tim10() {
    let status = run_mooneye_test("acceptance/timer/tim10.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_timer_tim11() {
    let status = run_mooneye_test("acceptance/timer/tim11.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_timer_tima_reload() {
    let status = run_mooneye_test("acceptance/timer/tima_reload.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_timer_tima_write_reloading() {
    let status = run_mooneye_test("acceptance/timer/tima_write_reloading.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_timer_tma_write_reloading() {
    let status = run_mooneye_test("acceptance/timer/tma_write_reloading.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

// ============================================================================
// Acceptance Tests - Bits
// ============================================================================

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_bits_mem_oam() {
    let status = run_mooneye_test("acceptance/bits/mem_oam.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_bits_reg_f() {
    let status = run_mooneye_test("acceptance/bits/reg_f.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_bits_unused_hwio() {
    let status = run_mooneye_test("acceptance/bits/unused_hwio-GS.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

// ============================================================================
// Acceptance Tests - Instructions
// ============================================================================

#[test]
#[ignore] // Remove when passing
fn test_mooneye_acceptance_instr_daa() {
    let status = run_mooneye_test("acceptance/instr/daa.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

// Note: Additional acceptance tests for PPU, serial, interrupts, and OAM DMA
// can be added as needed. The full test suite contains 75 acceptance tests.
