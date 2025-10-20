/// Battery RAM Persistence Demo
///
/// This example demonstrates how to use battery-backed RAM persistence
/// in a native Rust application.

use gb_core::GameBoy;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("=== EvilWasmBoy Battery RAM Demo ===\n");

    // Example 1: Load ROM and detect battery
    println!("Example 1: Battery Detection");
    println!("{}", "-".repeat(40));

    // Create a test ROM with MBC1+RAM+Battery
    let rom = create_test_rom_with_battery();
    let mut gb = GameBoy::new();

    match gb.load_rom(&rom) {
        Ok(_) => {
            if gb.has_battery() {
                println!("✓ Cartridge has battery-backed RAM");
                if let Some(ram_data) = gb.save_battery_ram() {
                    println!("✓ RAM size: {} bytes ({} KB)", ram_data.len(), ram_data.len() / 1024);
                }
            } else {
                println!("✗ Cartridge does not have battery");
            }
        }
        Err(e) => println!("Error loading ROM: {}", e),
    }

    println!();

    // Example 2: Write data and save to file
    println!("Example 2: Save to File");
    println!("{}", "-".repeat(40));

    let mut gb = GameBoy::new();
    gb.load_rom(&rom).unwrap();

    // Enable RAM (MBC1 requires writing 0x0A to 0x0000-0x1FFF)
    gb.write_byte(0x0000, 0x0A);

    // Write test data pattern
    println!("Writing test pattern to RAM...");
    for i in 0..256 {
        gb.write_byte(0xA000 + i as u16, (i % 256) as u8);
    }

    // Save to file
    let save_path = PathBuf::from("demo_save.sav");
    if let Some(ram_data) = gb.save_battery_ram() {
        match fs::write(&save_path, &ram_data) {
            Ok(_) => println!("✓ Saved {} bytes to {}", ram_data.len(), save_path.display()),
            Err(e) => println!("✗ Error saving: {}", e),
        }
    }

    println!();

    // Example 3: Load from file
    println!("Example 3: Load from File");
    println!("{}", "-".repeat(40));

    let mut gb2 = GameBoy::new();
    gb2.load_rom(&rom).unwrap();

    // Load save file
    match fs::read(&save_path) {
        Ok(save_data) => {
            if gb2.load_battery_ram(&save_data) {
                println!("✓ Loaded {} bytes from {}", save_data.len(), save_path.display());

                // Enable RAM and verify data
                gb2.write_byte(0x0000, 0x0A);

                // Check first few bytes
                print!("Verifying data... ");
                let mut all_match = true;
                for i in 0..256 {
                    let expected = (i % 256) as u8;
                    let actual = gb2.read_byte(0xA000 + i as u16);
                    if expected != actual {
                        println!("\n✗ Mismatch at offset {:#04X}: expected {:#02X}, got {:#02X}",
                            i, expected, actual);
                        all_match = false;
                        break;
                    }
                }
                if all_match {
                    println!("✓ All data verified!");
                }
            } else {
                println!("✗ Failed to load battery RAM");
            }
        }
        Err(e) => println!("✗ Error reading save file: {}", e),
    }

    println!();

    // Example 4: RAM banking (for 32KB RAM cartridges)
    println!("Example 4: RAM Banking");
    println!("{}", "-".repeat(40));

    let rom_banked = create_test_rom_with_banking();
    let mut gb3 = GameBoy::new();
    gb3.load_rom(&rom_banked).unwrap();

    // Enable RAM
    gb3.write_byte(0x0000, 0x0A);

    // Write to each RAM bank
    for bank in 0..4 {
        // Select RAM bank (MBC3 uses 0x4000-0x5FFF for RAM bank select)
        gb3.write_byte(0x4000, bank);

        // Write bank number to first byte of each bank
        gb3.write_byte(0xA000, 0x10 + bank);

        println!("Wrote to RAM bank {}: {:#02X}", bank, 0x10 + bank);
    }

    // Read back from each bank
    println!("Reading back from banks:");
    for bank in 0..4 {
        gb3.write_byte(0x4000, bank);
        let value = gb3.read_byte(0xA000);
        println!("  Bank {}: {:#02X} {}", bank, value,
            if value == 0x10 + bank { "✓" } else { "✗" });
    }

    // Save banked RAM
    if let Some(ram_data) = gb3.save_battery_ram() {
        println!("\n✓ Saved all {} banks ({} bytes)", 4, ram_data.len());

        // Verify each bank is in the save data
        for bank in 0..4 {
            let offset = (bank as usize) * 0x2000; // Each bank is 8KB
            let value = ram_data[offset];
            println!("  Bank {} at offset {:#06X}: {:#02X} {}",
                bank, offset, value,
                if value == 0x10 + bank { "✓" } else { "✗" });
        }
    }

    println!();

    // Clean up
    if save_path.exists() {
        fs::remove_file(&save_path).ok();
        println!("Cleaned up demo save file");
    }

    println!("\n=== Demo Complete ===");
}

/// Create a minimal ROM with MBC1+RAM+Battery
fn create_test_rom_with_battery() -> Vec<u8> {
    let mut rom = vec![0; 0x8000]; // 32KB ROM

    // ROM header
    rom[0x0147] = 0x03; // MBC1+RAM+Battery
    rom[0x0148] = 0x00; // 32KB ROM
    rom[0x0149] = 0x02; // 8KB RAM

    // Header checksum (simplified - not fully validated)
    rom[0x014D] = 0x00;

    rom
}

/// Create a minimal ROM with MBC3+RAM+Battery and 32KB RAM (4 banks)
fn create_test_rom_with_banking() -> Vec<u8> {
    let mut rom = vec![0; 0x8000]; // 32KB ROM

    // ROM header
    rom[0x0147] = 0x13; // MBC3+RAM+Battery
    rom[0x0148] = 0x00; // 32KB ROM
    rom[0x0149] = 0x03; // 32KB RAM (4 banks)

    rom
}
