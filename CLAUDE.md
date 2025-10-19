# CLAUDE.md - AI Developer Guide

This file provides guidance to Claude Code and other AI agents when working with this GameBoy emulator codebase.

## Project Vision

EvilWasmBoy is a **headless GameBoy Color emulator** designed specifically for:
1. **AI/ML research** - Reinforcement learning, agent training, automated gameplay
2. **Test automation** - Comprehensive ROM validation and regression testing
3. **Vision model testing** - Frame buffer export for GPT-4V, Claude Vision, etc.
4. **WASM deployment** - Run in browsers for web-based AI agents

## Architecture Philosophy

### Test-Driven Development

This project is built **test-first**. The testing infrastructure exists before the emulator is fully implemented:

1. Download comprehensive test ROM suites
2. Write integration tests that currently fail
3. Implement emulator features to pass tests
4. Refactor with confidence (tests prevent regressions)

### Headless Design

- **NO GUI** - No windowing system (winit, egui, sdl2)
- **NO audio output** - Audio state is emulated but not rendered
- **NO rendering** - GPU writes to memory buffer only
- **Minimal deps** - Only core emulation logic

### Agent-First API

The emulator exposes a simple programmatic interface:

```rust
let mut emu = GameBoy::new();
emu.load_rom(&rom_bytes)?;

loop {
    emu.press_button(Button::A);
    emu.step();  // Run one frame
    let pixels = emu.frame_buffer();  // 160×144×3 RGB bytes
    let screenshot = emu.screenshot_png()?;  // For vision models
}
```

## Workspace Structure

### `gb-core/` - Core Emulator Library

The main emulator implementation:

- `cpu.rs` - Sharp LR35902 CPU (Z80-derived)
- `mmu.rs` - Memory Management Unit
- `gpu.rs` - Picture Processing Unit (PPU)
- `apu.rs` - Audio Processing Unit (future)
- `cartridge.rs` - ROM loading and MBC handling
- `joypad.rs` - Input handling

**Design constraints**:
- `no_std` compatible where possible
- Cycle-accurate timing
- Zero allocations in hot paths (pre-allocated buffers)

### `gb-test-harness/` - Testing Infrastructure

Reusable testing utilities:

- `test_rom.rs` - ROM loading and metadata
- `test_runner.rs` - Test execution framework
- `serial_capture.rs` - Capture test output via serial port
- `timeout.rs` - Prevent infinite loops in tests

**Key feature**: This harness can be used by other emulator projects!

### Test ROM Organization

```
test_roms/
├── blargg/
│   ├── cpu_instrs/          # All CPU instructions
│   ├── instr_timing/        # Instruction cycle timing
│   ├── mem_timing/          # Memory access timing
│   └── dmg_sound/           # APU tests (future)
├── mooneye/
│   ├── acceptance/          # Core behavior tests
│   ├── emulator-only/       # Emulator-specific tests
│   └── manual-only/         # Tests requiring manual verification
└── acid2/                   # PPU rendering tests
```

## Testing Strategy

### Unit Tests

Located in each module (e.g., `cpu.rs`):

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_add_instruction() {
        // Test individual CPU instructions
    }
}
```

### Integration Tests

Located in `gb-core/tests/`:

```rust
#[test]
#[ignore]  // Starts ignored, remove when passing
fn test_blargg_cpu_instrs_01() {
    let rom = load_test_rom("blargg/cpu_instrs/01-special.gb");
    let result = run_test_rom(rom, 10_000_000);  // 10M cycles timeout
    assert_eq!(result.status, TestStatus::Passed);
}
```

### Serial Port Testing

Blargg's test ROMs output results via the serial port (0xFF01/0xFF02):

```
Running test: ADD
................
Passed
```

The test harness captures this output and parses it for pass/fail.

### Test Workflow

1. **Run tests**: `cargo test` (only passing tests run)
2. **See failures**: `cargo test -- --ignored` (run WIP tests)
3. **Implement feature**: Modify CPU/GPU/MMU code
4. **Validate**: Re-run specific test
5. **Mark passing**: Remove `#[ignore]` attribute

## Building and Running

### Native Development

```bash
# Run all passing tests
cargo test

# Run specific test suite
cargo test --test blargg_cpu_instrs

# Run with verbose output
cargo test -- --nocapture

# Run ignored (failing) tests
cargo test -- --ignored
```

### WASM Target

```bash
# Build for WASM
cargo build --target wasm32-unknown-unknown --release -p gb-core

# Optimize WASM binary
wasm-opt -Oz -o output.wasm target/wasm32-unknown-unknown/release/gb_core.wasm
```

### Download Test ROMs

```bash
# Automated download script
./scripts/download_test_roms.sh

# Or via Make
make setup
```

## Code Style Guidelines

### Naming Conventions

- **Registers**: `cpu.regs.a`, `cpu.regs.bc`, `cpu.regs.pc`
- **Flags**: `cpu.flags.zero`, `cpu.flags.carry`
- **Memory**: `mmu.read_byte(addr)`, `mmu.write_byte(addr, value)`
- **Cycles**: Return `u32` cycle count from CPU instructions

### Error Handling

```rust
// Use Result for fallible operations
pub fn load_rom(path: &str) -> Result<Vec<u8>, LoadError> { ... }

// Use panic! for internal emulator bugs
assert!(addr < 0x10000, "Address out of bounds: {:#X}", addr);
```

### Performance Considerations

1. **Pre-allocate buffers**: Frame buffer is fixed 160×144×3 bytes
2. **Inline hot paths**: Use `#[inline]` on `read_byte`, `write_byte`
3. **Minimize allocations**: Reuse buffers, avoid Vec in tight loops
4. **Profile first**: Use `cargo bench` before optimizing

## GameBoy Hardware Reference

### Memory Map

```
0x0000-0x3FFF: ROM Bank 0 (fixed)
0x4000-0x7FFF: ROM Bank 1-N (switchable)
0x8000-0x9FFF: VRAM
0xA000-0xBFFF: External RAM (cartridge)
0xC000-0xDFFF: Work RAM
0xE000-0xFDFF: Echo RAM (mirror of 0xC000-0xDDFF)
0xFE00-0xFE9F: Sprite Attribute Table (OAM)
0xFEA0-0xFEFF: Unusable
0xFF00-0xFF7F: I/O Registers
0xFF80-0xFFFE: High RAM (HRAM)
0xFFFF: Interrupt Enable Register
```

### Serial Port (for testing)

- **0xFF01**: Serial data transfer
- **0xFF02**: Serial control
  - Bit 7: Transfer enable (1 = start)
  - Bit 0: Clock select (internal/external)

Test ROMs write ASCII characters to 0xFF01 when transfer is enabled.

### CPU Timing

- **M-cycles**: CPU operations (1 M-cycle = 4 T-cycles)
- **T-cycles**: Clock cycles (4.194304 MHz for DMG)
- **Frame**: ~70224 T-cycles (59.73 Hz)

## Development Workflow for AI Agents

### When implementing a new CPU instruction:

1. **Find the opcode**: Check opcodes in `cpu/opcodes.rs`
2. **Read spec**: GameBoy CPU manual or existing reference
3. **Write test**: Add unit test in `cpu.rs`
4. **Implement**: Write the instruction handler
5. **Validate**: Run Blargg test to verify correctness
6. **Document cycles**: Ensure correct cycle count is returned

### When debugging test failures:

1. **Enable logging**: `RUST_LOG=debug cargo test`
2. **Check serial output**: See what the test ROM prints
3. **Compare state**: Log registers before/after failing instruction
4. **Run single test**: `cargo test test_name -- --nocapture`
5. **Use reference**: Compare against known-good emulator

## Common Pitfalls

1. **Forgetting to advance PC**: Always increment PC after fetching bytes
2. **Wrong cycle counts**: Double-check GameBoy CPU manual
3. **Flag calculations**: Zero flag, carry flag, half-carry are tricky
4. **Memory access timing**: Some operations take extra cycles
5. **HALT behavior**: CPU halts but timers continue

## Resources

- [Pan Docs](https://gbdev.io/pandocs/) - Comprehensive GameBoy documentation
- [GameBoy CPU Manual](http://marc.rawer.de/Gameboy/Docs/GBCPUman.pdf)
- [Blargg's Tests](https://github.com/retrio/gb-test-roms)
- [Mooneye GB](https://github.com/Gekkio/mooneye-gb)

## Next Steps for Implementation

1. ✅ Set up testing infrastructure (this phase)
2. ⬜ Implement basic CPU (load, arithmetic, jumps)
3. ⬜ Implement memory mapping (MMU)
4. ⬜ Pass Blargg cpu_instrs tests
5. ⬜ Implement basic GPU (mode switching)
6. ⬜ Implement tile rendering
7. ⬜ Pass timing tests
8. ⬜ Implement sprites and scrolling
9. ⬜ WASM bindings and web deployment

## AI Agent Tips

- **Always run tests** before and after changes
- **Start simple**: Get basic instructions working before complex ones
- **Use test ROMs**: They're more reliable than manual testing
- **Document cycle counts**: Critical for timing accuracy
- **Ask before optimizing**: Correctness first, speed later
