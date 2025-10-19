/// Basic smoke tests to verify the emulator and test harness work
use gb_core::GameBoy;

/// Helper function to create a minimal ROM with test code
fn load_test_rom(gb: &mut GameBoy, code: &[u8]) {
    // Create minimal ROM header
    let mut rom = vec![0; 0x150];

    // Copy code starting at 0x0000
    let copy_len = code.len().min(rom.len());
    rom[..copy_len].copy_from_slice(&code[..copy_len]);

    // Set required header fields
    rom[0x0147] = 0x00; // ROM only (no MBC)
    rom[0x0148] = 0x00; // 32KB ROM
    rom[0x0149] = 0x00; // No RAM

    // Pad to 32KB
    rom.resize(0x8000, 0);

    // Load ROM
    gb.load_rom(&rom).unwrap();

    // Reset PC to 0x0000 for test code (load_rom sets it to 0x0100)
    gb.cpu.regs.pc = 0x0000;
}

#[test]
fn test_emulator_creation() {
    let gb = GameBoy::new();
    assert_eq!(gb.cpu.regs.pc, 0x0000);
    assert_eq!(gb.cpu.regs.sp, 0xFFFE);
}

#[test]
fn test_rom_loading() {
    let mut gb = GameBoy::new();

    // Create a minimal ROM (at least 0x150 bytes)
    let mut rom = vec![0; 0x150];

    // Set ROM header (minimal valid header)
    rom[0x100] = 0x00; // NOP
    rom[0x101] = 0xC3; // JP 0x0150
    rom[0x102] = 0x50;
    rom[0x103] = 0x01;
    rom[0x0147] = 0x00; // ROM only
    rom[0x0148] = 0x00; // 32KB
    rom[0x0149] = 0x00; // No RAM

    let result = gb.load_rom(&rom);
    assert!(result.is_ok());
}

#[test]
fn test_cpu_step() {
    let mut gb = GameBoy::new();
    load_test_rom(&mut gb, &[0x00]); // NOP

    let cycles = gb.step();
    assert_eq!(cycles, 4); // NOP takes 4 cycles
    assert_eq!(gb.cpu.regs.pc, 0x0001); // PC should advance
}

#[test]
fn test_serial_output() {
    let mut gb = GameBoy::new();

    // Write to serial data register
    gb.write_byte(0xFF01, b'H');
    // Trigger transfer (bit 7 = 1)
    gb.write_byte(0xFF02, 0x81);

    // Write another character
    gb.write_byte(0xFF01, b'i');
    gb.write_byte(0xFF02, 0x81);

    let output = gb.cpu.mmu.serial_output_string();
    assert_eq!(output, "Hi");
}

#[test]
fn test_memory_operations() {
    let mut gb = GameBoy::new();

    // Test WRAM write/read
    gb.write_byte(0xC000, 0x42);
    assert_eq!(gb.read_byte(0xC000), 0x42);

    // Test echo RAM
    gb.write_byte(0xE000, 0x43);
    assert_eq!(gb.read_byte(0xC000), 0x43);
}

#[test]
fn test_register_operations() {
    let mut gb = GameBoy::new();
    load_test_rom(&mut gb, &[0x3E, 0x42]); // LD A, n

    gb.step();

    assert_eq!(gb.cpu.regs.a, 0x42);
    assert_eq!(gb.cpu.regs.pc, 0x0002);
}

#[test]
fn test_xor_instruction() {
    let mut gb = GameBoy::new();
    load_test_rom(&mut gb, &[0xAF]); // XOR A

    gb.cpu.regs.a = 0xFF;
    gb.step();

    assert_eq!(gb.cpu.regs.a, 0x00);
    assert_eq!(gb.cpu.regs.f.zero, true);
    assert_eq!(gb.cpu.regs.f.subtract, false);
    assert_eq!(gb.cpu.regs.f.half_carry, false);
    assert_eq!(gb.cpu.regs.f.carry, false);
}

#[test]
fn test_halt_instruction() {
    let mut gb = GameBoy::new();
    load_test_rom(&mut gb, &[0x76]); // HALT

    gb.step();

    assert_eq!(gb.cpu.halted, true);

    // CPU should still consume cycles when halted
    let cycles = gb.step();
    assert_eq!(cycles, 4);
}

#[test]
fn test_jump_instruction() {
    let mut gb = GameBoy::new();
    load_test_rom(&mut gb, &[0xC3, 0x34, 0x12]); // JP nn

    gb.step();
    assert_eq!(gb.cpu.regs.pc, 0x1234);
}

#[test]
fn test_step_cycles() {
    let mut gb = GameBoy::new();
    load_test_rom(&mut gb, &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]); // 10 NOPs

    let total_cycles = gb.step_cycles(20);
    assert!(total_cycles >= 20); // Should execute at least 20 cycles
    assert_eq!(gb.cpu.regs.pc, 5); // Should have executed 5 NOPs (5 * 4 = 20 cycles)
}
