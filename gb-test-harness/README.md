# GameBoy Test Harness

A reusable testing framework for GameBoy emulators. This harness can run test ROMs and automatically parse their output to determine pass/fail status.

## Features

- **Test ROM loading** - Load GameBoy ROM files for testing
- **Serial port capture** - Capture output from test ROMs via serial port (0xFF01/0xFF02)
- **Automatic result parsing** - Parse "Passed"/"Failed" from serial output
- **Timeout handling** - Prevent infinite loops with cycle-based timeouts
- **Configurable execution** - Adjust max cycles and check intervals

## Usage

### Basic Test

```rust
use gb_test_harness::{TestRom, run_test_rom_default};

#[test]
fn test_my_rom() {
    let rom = TestRom::load("test_roms/cpu_instrs.gb").unwrap();
    let result = run_test_rom_default(rom);

    assert!(result.status.is_passed());
}
```

### With Configuration

```rust
use gb_test_harness::{TestRom, TestConfig, run_test_rom};

#[test]
fn test_with_config() {
    let rom = TestRom::load("test_roms/instr_timing.gb").unwrap();

    let config = TestConfig::default()
        .with_max_cycles(10_000_000)  // 10M cycles
        .with_check_interval(50_000);  // Check every 50K cycles

    let result = run_test_rom(rom, config);

    println!("Serial output:\n{}", result.serial_output);
    assert!(result.status.is_passed());
}
```

## Test Result Parsing

The harness automatically detects test results from serial output:

### Blargg's Test ROMs

Blargg's ROMs output text like:
```
cpu_instrs

01-special          passed
02-interrupts       passed
03-op sp,hl         passed
...

Passed
```

The harness detects the "Passed" keyword.

### Mooneye Test ROMs

Mooneye ROMs typically use magic numbers written to specific memory addresses. Future versions of this harness will support this detection method.

## Configuration Options

### `TestConfig`

- **`max_cycles`**: Maximum number of CPU cycles before timeout
  - Default: 100,000,000 (about 24 seconds)
  - Recommendation: 10M-50M for most tests

- **`check_interval`**: How often to check serial output
  - Default: 10,000 cycles
  - Recommendation: 10K-100K depending on test length

## Example: Integration Test

```rust
use gb_test_harness::{TestRom, run_test_rom, TestConfig};

#[test]
#[ignore] // Remove when emulator passes this test
fn test_blargg_cpu_instrs_01() {
    let path = "test_roms/blargg/cpu_instrs_01_special.gb";
    let rom = TestRom::load(path).expect("ROM not found");

    let config = TestConfig::default()
        .with_max_cycles(30_000_000);

    let result = run_test_rom(rom, config);

    // Print results for debugging
    eprintln!("Test: {}", result.rom_name);
    eprintln!("Status: {:?}", result.status);
    eprintln!("Cycles: {}", result.cycles_executed);
    eprintln!("\nSerial Output:\n{}", result.serial_output);

    assert!(result.status.is_passed(), "Test failed: {:?}", result.status);
}
```

## How Serial Port Testing Works

GameBoy test ROMs output results via the serial port:

1. ROM writes a byte to **0xFF01** (serial data register)
2. ROM writes **0x81** to **0xFF02** (serial control - start transfer)
3. Test harness captures the byte
4. ROM repeats for each character

Example test output:
```
Running test: ADD
.................
Passed
```

## Test ROM Sources

### Blargg's Test ROMs
- **Repository**: https://github.com/retrio/gb-test-roms
- **Tests**: CPU instructions, timing, memory access
- **Output**: Serial port text

### Mooneye GB Test Suite
- **Repository**: https://github.com/Gekkio/mooneye-test-suite
- **Tests**: Hardware behavior, edge cases
- **Output**: Magic numbers to specific addresses

### Download Script

Use the included download script:
```bash
./scripts/download_test_roms.sh
```

## Reusing This Harness

This harness is designed to be reusable with any GameBoy emulator:

1. Add `gb-test-harness` as a dev dependency
2. Ensure your emulator implements:
   - ROM loading
   - Serial port registers (0xFF01, 0xFF02)
   - Step execution with cycle counting
3. Create test files using `run_test_rom()`

Example `Cargo.toml`:
```toml
[dev-dependencies]
gb-test-harness = { path = "../gb-test-harness" }
```

## Troubleshooting

### Test times out
- Increase `max_cycles` in config
- Check if emulator is stuck in infinite loop
- Verify CPU instruction implementation

### Test never passes
- Check serial output for error messages
- Enable logging: `RUST_LOG=debug cargo test`
- Compare behavior with reference emulator

### ROM not found
- Run `./scripts/download_test_roms.sh`
- Verify path is correct relative to workspace root
- Check that ROM file exists

## Future Enhancements

- [ ] Mooneye magic number detection
- [ ] Visual diff for PPU tests
- [ ] Cycle count validation
- [ ] Automated bisection for failures
- [ ] JSON test result export
- [ ] Integration with CI/CD
