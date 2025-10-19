use std::path::{Path, PathBuf};
use std::time::Duration;

pub use gb_core::GameBoy;

/// Test ROM metadata and data
#[derive(Debug, Clone)]
pub struct TestRom {
    pub name: String,
    pub path: PathBuf,
    pub data: Vec<u8>,
}

impl TestRom {
    /// Load a test ROM from a file path
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, std::io::Error> {
        let path = path.as_ref();
        let data = std::fs::read(path)?;
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();

        Ok(Self {
            name,
            path: path.to_path_buf(),
            data,
        })
    }

    /// Create a test ROM from raw bytes (for testing)
    pub fn from_bytes(name: impl Into<String>, data: Vec<u8>) -> Self {
        Self {
            name: name.into(),
            path: PathBuf::new(),
            data,
        }
    }
}

/// Test execution result
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestStatus {
    Passed,
    Failed(String),
    Timeout,
    Error(String),
}

impl TestStatus {
    pub fn is_passed(&self) -> bool {
        matches!(self, TestStatus::Passed)
    }

    pub fn is_failed(&self) -> bool {
        matches!(self, TestStatus::Failed(_))
    }
}

/// Result of running a test ROM
#[derive(Debug, Clone)]
pub struct TestResult {
    pub rom_name: String,
    pub status: TestStatus,
    pub serial_output: String,
    pub cycles_executed: u64,
    pub duration: Duration,
}

impl TestResult {
    pub fn new(rom_name: String, status: TestStatus, serial_output: String, cycles: u64, duration: Duration) -> Self {
        Self {
            rom_name,
            status,
            serial_output,
            cycles_executed: cycles,
            duration,
        }
    }
}

/// Test runner configuration
#[derive(Debug, Clone)]
pub struct TestConfig {
    /// Maximum cycles to execute before timeout
    pub max_cycles: u64,
    /// Check serial output every N cycles
    pub check_interval: u64,
}

impl Default for TestConfig {
    fn default() -> Self {
        Self {
            max_cycles: 100_000_000, // 100M cycles (~24 seconds at 4MHz)
            check_interval: 10_000,  // Check every 10K cycles
        }
    }
}

impl TestConfig {
    pub fn with_max_cycles(mut self, cycles: u64) -> Self {
        self.max_cycles = cycles;
        self
    }

    pub fn with_check_interval(mut self, interval: u64) -> Self {
        self.check_interval = interval;
        self
    }
}

/// Run a test ROM and return the result
pub fn run_test_rom(rom: TestRom, config: TestConfig) -> TestResult {
    let start = std::time::Instant::now();
    let mut gb = GameBoy::new();

    // Load ROM
    if let Err(e) = gb.load_rom(&rom.data) {
        return TestResult::new(
            rom.name,
            TestStatus::Error(format!("Failed to load ROM: {}", e)),
            String::new(),
            0,
            start.elapsed(),
        );
    }

    let mut total_cycles = 0u64;
    let mut last_output_len = 0;

    loop {
        // Execute a chunk of instructions
        for _ in 0..config.check_interval {
            let cycles = gb.step();
            total_cycles += cycles as u64;

            if total_cycles >= config.max_cycles {
                let serial = gb.cpu.mmu.serial_output_string();
                return TestResult::new(
                    rom.name,
                    TestStatus::Timeout,
                    serial,
                    total_cycles,
                    start.elapsed(),
                );
            }
        }

        // Check serial output for test results
        let serial_output = gb.cpu.mmu.serial_output_string();

        // Only check if output has changed
        if serial_output.len() != last_output_len {
            last_output_len = serial_output.len();

            if let Some(status) = parse_test_result(&serial_output) {
                return TestResult::new(
                    rom.name,
                    status,
                    serial_output,
                    total_cycles,
                    start.elapsed(),
                );
            }
        }
    }
}

/// Parse serial output to determine test status
///
/// Blargg's test ROMs output:
/// - "Passed" or "Passed\n" for success
/// - "Failed" or specific error messages for failure
///
/// Mooneye test ROMs typically use:
/// - Magic numbers: 3, 5, 8, 13, 21, 34 written to specific addresses
fn parse_test_result(output: &str) -> Option<TestStatus> {
    let output_lower = output.to_lowercase();

    // Check for "Passed"
    if output_lower.contains("passed") {
        return Some(TestStatus::Passed);
    }

    // Check for "Failed"
    if output_lower.contains("failed") {
        return Some(TestStatus::Failed(output.to_string()));
    }

    // Check for error patterns
    if output_lower.contains("error") {
        return Some(TestStatus::Failed(output.to_string()));
    }

    None
}

/// Helper to run test ROM with default configuration
pub fn run_test_rom_default(rom: TestRom) -> TestResult {
    run_test_rom(rom, TestConfig::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_result_passed() {
        assert!(parse_test_result("Passed").unwrap().is_passed());
        assert!(parse_test_result("Test Passed\n").unwrap().is_passed());
    }

    #[test]
    fn test_parse_result_failed() {
        let result = parse_test_result("Failed: Some error");
        assert!(result.is_some());
        assert!(result.unwrap().is_failed());
    }

    #[test]
    fn test_config_builder() {
        let config = TestConfig::default()
            .with_max_cycles(50_000)
            .with_check_interval(1000);

        assert_eq!(config.max_cycles, 50_000);
        assert_eq!(config.check_interval, 1000);
    }
}
