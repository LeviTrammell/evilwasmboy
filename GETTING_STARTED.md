# Getting Started with EvilWasmBoy

Welcome! This document will guide you through using the GameBoy emulator testing infrastructure.

## 🎯 What We've Built

A **test-first GameBoy emulator** with comprehensive testing infrastructure:

- ✅ **gb-core** - **COMPLETE CPU implementation** with all 512 instructions
- ✅ **gb-test-harness** - Reusable testing framework for ROM validation
- ✅ **Integration tests** - **12/14 Blargg tests passing** (all 11 CPU instruction tests ✅)
- ✅ **Build automation** - Makefile with convenient commands
- ✅ **WASM support** - Ready to compile to WebAssembly
- ✅ **Interrupt system** - Full interrupt handling with timer
- ✅ **Minimal PPU** - LY register and mode timing

## 🚀 Quick Start

### 1. Download Test ROMs

```bash
make setup
```

This downloads Blargg's comprehensive CPU test suite.

### 2. Run Tests

```bash
# Run all passing tests
make test

# Run only basic smoke tests
make test-basic

# See what needs to be implemented (shows failing tests)
make test-ignored
```

### 3. Current Status

**Basic Tests (10/10):**
- ✅ Emulator creation
- ✅ ROM loading
- ✅ CPU step execution
- ✅ Serial output capture
- ✅ Memory operations
- ✅ Step cycles
- ✅ Register load operations
- ✅ Jump instruction
- ✅ HALT instruction
- ✅ XOR instruction

**Blargg CPU Instruction Tests (11/11):**
- ✅ cpu_instrs_01_special
- ✅ cpu_instrs_02_interrupts
- ✅ cpu_instrs_03_op_sp_hl
- ✅ cpu_instrs_04_op_r_imm
- ✅ cpu_instrs_05_op_rp
- ✅ cpu_instrs_06_ld_r_r
- ✅ cpu_instrs_07_jr_jp_call_ret_rst
- ✅ cpu_instrs_08_misc
- ✅ cpu_instrs_09_op_r_r
- ✅ cpu_instrs_10_bit_ops
- ✅ cpu_instrs_11_op_a_hl

**Additional Blargg Tests (1/3):**
- ✅ instr_timing
- ❌ mem_timing (requires cycle-perfect memory access)
- ❌ mem_timing_2 (requires full PPU implementation)

**Overall: 12/14 Blargg tests passing (86%)**

## 🔄 Development Workflow

### The Test-Driven Loop

1. **Run tests** to see what's failing:
   ```bash
   cargo test --package gb-core --test test_basic
   ```

2. **Implement CPU features** in `gb-core/src/cpu.rs`:
   - Look at failing test to understand requirement
   - Implement the instruction
   - Check cycle count is correct

3. **Re-run tests** to validate:
   ```bash
   cargo test --package gb-core --test test_basic
   ```

4. **Refactor** with confidence - tests prevent regressions

### Example: Implementing a Missing Instruction

Let's say `test_xor_instruction` is failing. Here's how to fix it:

1. **Look at the test** (`gb-core/tests/test_basic.rs:83`):
   ```rust
   gb.write_byte(0x0000, 0xAF); // XOR A
   gb.step();
   assert_eq!(gb.cpu.regs.a, 0x00);
   ```

2. **Check CPU implementation** (`gb-core/src/cpu.rs:104`):
   ```rust
   0xAF => {
       self.regs.a = 0;  // Currently wrong - should XOR
       // ... set flags ...
   }
   ```

3. **Fix the instruction**:
   ```rust
   0xAF => {
       self.regs.a ^= self.regs.a;  // XOR with self
       self.regs.f.zero = self.regs.a == 0;
       // ...
   }
   ```

4. **Re-run test**:
   ```bash
   cargo test test_xor_instruction
   ```

## 📊 Running Blargg Tests

The CPU is now fully implemented! Run Blargg's comprehensive tests:

```bash
# Run specific Blargg test
cargo test --test test_blargg test_blargg_cpu_instrs_01 -- --ignored

# Run all Blargg tests (will take time!)
make test-cpu
```

The Blargg tests output detailed results via serial port, which the harness captures.

## 🏗️ Building

### Native Build

```bash
# Debug build
make build

# Release build (optimized)
make build-release
```

### WASM Build

```bash
# Install WASM target (one-time)
rustup target add wasm32-unknown-unknown

# Build for WASM
make build-wasm
```

The WASM binary will be at:
```
target/wasm32-unknown-unknown/release/gb_core.wasm
```

## 📁 Project Structure

```
evilwasmboy/
├── gb-core/               # Core emulator library
│   ├── src/
│   │   ├── lib.rs         # Public API
│   │   ├── cpu.rs         # CPU implementation
│   │   ├── mmu.rs         # Memory management
│   │   └── registers.rs   # CPU registers
│   └── tests/             # Integration tests
│       ├── test_basic.rs  # Basic smoke tests
│       └── test_blargg.rs # Blargg ROM tests
│
├── gb-test-harness/       # Reusable test framework
│   ├── src/lib.rs         # TestRom, TestRunner, etc.
│   └── README.md          # Harness documentation
│
├── scripts/
│   └── download_test_roms.sh  # Automated ROM downloader
│
├── test_roms/             # Downloaded test ROMs (gitignored)
│   └── blargg/
│
├── Makefile               # Build automation
├── CLAUDE.md              # AI developer guide
└── README.md              # Project overview
```

## 🎓 Implementation Status

### Phase 1: Basic CPU ✅ COMPLETE
- ✅ LD A, n (load immediate)
- ✅ JP nn (unconditional jump)
- ✅ HALT instruction
- ✅ XOR A instruction

### Phase 2: Complete CPU Instructions ✅ COMPLETE
- ✅ All LD instructions (all variants)
- ✅ All arithmetic (ADD, SUB, ADC, SBC, INC, DEC)
- ✅ All logic (AND, OR, XOR, CP)
- ✅ All rotates/shifts (RLCA, RLA, RRCA, RRA, RLC, RL, RRC, RR, SLA, SRA, SRL, SWAP)
- ✅ All stack operations (PUSH, POP, CALL, RET, RETI, RST)
- ✅ All CB-prefixed instructions (256 opcodes)
- ✅ All jump/call variants with conditions
- ✅ Special instructions (DAA, CPL, CCF, SCF, STOP)

**Total: 512 instructions implemented (256 base + 256 CB-prefixed)**

### Phase 3: Memory & Timing ✅ MOSTLY COMPLETE
- ✅ Accurate cycle counts for all instructions
- ✅ Full interrupt system (IME, IE, IF)
- ✅ Timer hardware (DIV, TIMA, TMA, TAC)
- ✅ EI delay mechanism
- ✅ HALT wake-up behavior
- ✅ Instruction timing test passing
- ⚠️ Memory timing tests (2/3 require cycle-perfect PPU - beyond CPU scope)

### Phase 4: Graphics 🚧 MINIMAL IMPLEMENTATION
- ✅ PPU mode states (0-3)
- ✅ LY register (scanline counter)
- ✅ STAT register
- ✅ V-Blank interrupt
- ✅ Mode timing (80/172/204 cycles)
- ❌ Tile rendering (not needed for CPU tests)
- ❌ Sprites (not needed for CPU tests)
- ❌ Visual tests (future work)

## 🐛 Debugging Tips

### View test output
```bash
cargo test test_name -- --nocapture
```

### Enable logging
```bash
RUST_LOG=debug cargo test
```

### Run single test
```bash
cargo test --package gb-core --test test_basic test_xor_instruction
```

### Check what Blargg test outputs
```bash
cargo test test_blargg_cpu_instrs_01 -- --ignored --nocapture
```

## 📚 Resources

### GameBoy Documentation
- [Pan Docs](https://gbdev.io/pandocs/) - Comprehensive GB documentation
- [GameBoy CPU Manual](http://marc.rawer.de/Gameboy/Docs/GBCPUman.pdf)
- [GB Opcode Table](https://www.pastraiser.com/cpu/gameboy/gameboy_opcodes.html)

### Test ROMs
- [Blargg's Tests](https://github.com/retrio/gb-test-roms)
- [Mooneye GB](https://github.com/Gekkio/mooneye-test-suite)

### Reference Emulators
- [SameBoy](https://github.com/LIJI32/SameBoy) - Highly accurate
- [Gambatte](https://github.com/sinamas/gambatte) - Accurate, good reference

## 💡 Tips for Success

1. **Start simple** - Get basic instructions working before complex ones
2. **Use the tests** - They tell you exactly what to implement
3. **Check cycle counts** - Timing is critical for accuracy
4. **Refer to Pan Docs** - Your best friend for GB hardware
5. **Compare with reference** - Run same ROM on SameBoy to compare

## 🤝 Working with AI Agents

This project is designed to be AI-friendly:

- Read `CLAUDE.md` for architecture and design decisions
- Use tests to validate changes
- Check test output to see what's broken
- Implement incrementally using test-driven development

---

## 🎉 Achievement Unlocked!

**The GameBoy CPU is fully functional!**

```bash
# Run all basic tests (should all pass)
make test-basic

# Run all CPU instruction tests (11/11 passing)
cargo test --package gb-core --test test_blargg -- --ignored

# Run a single Blargg test
cargo test --test test_blargg test_blargg_cpu_instrs_01 -- --ignored --nocapture
```

### What Works
- ✅ **512 CPU instructions** fully implemented and tested
- ✅ **All arithmetic, logic, and bit operations**
- ✅ **Complete interrupt system** with timer
- ✅ **Proper flag handling** (Z, N, H, C)
- ✅ **Accurate cycle counts** for instruction timing
- ✅ **Stack operations** and subroutines
- ✅ **HALT/STOP** behavior with interrupt wake-up

### What's Left (Optional)
- ⚠️ **Memory timing tests** - require cycle-perfect PPU (very difficult)
- 🎨 **Graphics rendering** - tile/sprite drawing (future work)
- 🔊 **Sound (APU)** - audio processing (future work)

The emulator is now ready for running GameBoy ROMs! 🎮
