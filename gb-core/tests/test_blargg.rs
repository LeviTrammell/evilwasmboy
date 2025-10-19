use gb_test_harness::{run_test_rom, TestConfig, TestRom, TestStatus};
use std::path::PathBuf;

/// Helper to get test ROM path
fn test_rom_path(filename: &str) -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.pop(); // Go up to workspace root
    path.push("test_roms");
    path.push("blargg");
    path.push(filename);
    path
}

/// Helper to run a Blargg test ROM
fn run_blargg_test(filename: &str) -> TestStatus {
    let path = test_rom_path(filename);

    if !path.exists() {
        eprintln!("⚠️  Test ROM not found: {:?}", path);
        eprintln!("   Run: ./scripts/download_test_roms.sh");
        return TestStatus::Error(format!("ROM not found: {:?}", path));
    }

    let rom = TestRom::load(&path).expect("Failed to load ROM");

    let config = TestConfig::default()
        .with_max_cycles(500_000_000) // 500M cycles
        .with_check_interval(100_000); // Check every 100K cycles

    let result = run_test_rom(rom, config);

    println!("\n{}", "=".repeat(60));
    println!("Test: {}", result.rom_name);
    println!("{}", "=".repeat(60));
    println!("Status: {:?}", result.status);
    println!("Cycles: {}", result.cycles_executed);
    println!("Duration: {:?}", result.duration);
    println!("\nSerial Output:");
    println!("{}", "-".repeat(60));
    println!("{}", result.serial_output);
    println!("{}", "=".repeat(60));

    result.status
}

// ============================================================================
// Blargg CPU Instruction Tests
// ============================================================================
// These tests are initially marked with #[ignore] because the emulator
// is not yet fully implemented. Remove #[ignore] as features are completed.

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_01_special() {
    let status = run_blargg_test("cpu_instrs_01_special.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_02_interrupts() {
    let status = run_blargg_test("cpu_instrs_02_interrupts.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_03_op_sp_hl() {
    let status = run_blargg_test("cpu_instrs_03_op_sp_hl.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_04_op_r_imm() {
    let status = run_blargg_test("cpu_instrs_04_op_r_imm.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_05_op_rp() {
    let status = run_blargg_test("cpu_instrs_05_op_rp.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_06_ld_r_r() {
    let status = run_blargg_test("cpu_instrs_06_ld_r_r.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_07_jr_jp_call_ret_rst() {
    let status = run_blargg_test("cpu_instrs_07_jr_jp_call_ret_rst.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_08_misc() {
    let status = run_blargg_test("cpu_instrs_08_misc.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_09_op_r_r() {
    let status = run_blargg_test("cpu_instrs_09_op_r_r.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_10_bit_ops() {
    let status = run_blargg_test("cpu_instrs_10_bit_ops.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_cpu_instrs_11_op_a_hl() {
    let status = run_blargg_test("cpu_instrs_11_op_a_hl.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

// ============================================================================
// Blargg Timing Tests
// ============================================================================

#[test]
#[ignore] // Remove when passing
fn test_blargg_instr_timing() {
    let status = run_blargg_test("instr_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_mem_timing() {
    let status = run_blargg_test("mem_timing.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}

#[test]
#[ignore] // Remove when passing
fn test_blargg_mem_timing_2() {
    let status = run_blargg_test("mem_timing_2.gb");
    assert!(status.is_passed(), "Test failed: {:?}", status);
}
