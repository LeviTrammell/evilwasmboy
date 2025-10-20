/// Battery RAM Persistence Tests
///
/// Tests the save/load functionality for battery-backed cartridges

use gb_core::{GameBoy, cartridge::CartridgeType};

/// Create a minimal ROM with specified cartridge type
fn create_test_rom(cart_type: u8, rom_size: u8, ram_size: u8) -> Vec<u8> {
    let rom_bytes = match rom_size {
        0x00 => 0x8000,   // 32KB
        0x01 => 0x10000,  // 64KB
        0x02 => 0x20000,  // 128KB
        _ => 0x8000,
    };

    let mut rom = vec![0; rom_bytes];
    rom[0x0147] = cart_type;  // Cartridge type
    rom[0x0148] = rom_size;   // ROM size
    rom[0x0149] = ram_size;   // RAM size

    // Add valid header checksum (not strictly required for tests)
    rom[0x014D] = 0x00;

    rom
}

#[test]
fn test_no_battery_cartridge() {
    let rom = create_test_rom(0x00, 0x00, 0x00); // ROM only
    let mut gb = GameBoy::new();
    gb.load_rom(&rom).unwrap();

    // ROM-only cartridge should not have battery
    assert!(!gb.has_battery());
    assert!(gb.save_battery_ram().is_none());
}

#[test]
fn test_mbc1_battery_detection() {
    let rom = create_test_rom(0x03, 0x00, 0x02); // MBC1+RAM+Battery, 8KB RAM
    let mut gb = GameBoy::new();
    gb.load_rom(&rom).unwrap();

    // Should detect battery
    assert!(gb.has_battery());

    // Should be able to get RAM data
    let ram_data = gb.save_battery_ram();
    assert!(ram_data.is_some());

    // RAM should be 8KB (0x2000 bytes)
    let ram = ram_data.unwrap();
    assert_eq!(ram.len(), 0x2000);
}

#[test]
fn test_mbc3_battery_detection() {
    let rom = create_test_rom(0x13, 0x00, 0x03); // MBC3+RAM+Battery, 32KB RAM
    let mut gb = GameBoy::new();
    gb.load_rom(&rom).unwrap();

    assert!(gb.has_battery());

    let ram_data = gb.save_battery_ram().unwrap();
    // RAM should be 32KB (0x8000 bytes = 4 banks * 8KB)
    assert_eq!(ram_data.len(), 0x8000);
}

#[test]
fn test_mbc5_battery_detection() {
    let rom = create_test_rom(0x1B, 0x00, 0x02); // MBC5+RAM+Battery, 8KB RAM
    let mut gb = GameBoy::new();
    gb.load_rom(&rom).unwrap();

    assert!(gb.has_battery());

    let ram_data = gb.save_battery_ram().unwrap();
    assert_eq!(ram_data.len(), 0x2000);
}

#[test]
fn test_ram_write_and_save() {
    let rom = create_test_rom(0x03, 0x00, 0x02); // MBC1+RAM+Battery, 8KB RAM
    let mut gb = GameBoy::new();
    gb.load_rom(&rom).unwrap();

    // Enable RAM (write 0x0A to 0x0000-0x1FFF)
    gb.write_byte(0x0000, 0x0A);

    // Write test pattern to RAM
    gb.write_byte(0xA000, 0x42);
    gb.write_byte(0xA001, 0x13);
    gb.write_byte(0xA100, 0xFF);
    gb.write_byte(0xAFFF, 0x99);

    // Read back to verify
    assert_eq!(gb.read_byte(0xA000), 0x42);
    assert_eq!(gb.read_byte(0xA001), 0x13);
    assert_eq!(gb.read_byte(0xA100), 0xFF);
    assert_eq!(gb.read_byte(0xAFFF), 0x99);

    // Save RAM data
    let ram_data = gb.save_battery_ram().unwrap();

    // Verify data was saved correctly
    assert_eq!(ram_data[0x0000], 0x42);
    assert_eq!(ram_data[0x0001], 0x13);
    assert_eq!(ram_data[0x0100], 0xFF);
    assert_eq!(ram_data[0x0FFF], 0x99);
}

#[test]
fn test_load_battery_ram() {
    let rom = create_test_rom(0x03, 0x00, 0x02); // MBC1+RAM+Battery, 8KB RAM
    let mut gb = GameBoy::new();
    gb.load_rom(&rom).unwrap();

    // Create save data with test pattern
    let mut save_data = vec![0; 0x2000];
    save_data[0x0000] = 0xAA;
    save_data[0x0001] = 0xBB;
    save_data[0x1000] = 0xCC;
    save_data[0x1FFF] = 0xDD;

    // Load save data
    assert!(gb.load_battery_ram(&save_data));

    // Enable RAM
    gb.write_byte(0x0000, 0x0A);

    // Verify data was loaded correctly
    assert_eq!(gb.read_byte(0xA000), 0xAA);
    assert_eq!(gb.read_byte(0xA001), 0xBB);
    assert_eq!(gb.read_byte(0xB000), 0xCC);
    assert_eq!(gb.read_byte(0xBFFF), 0xDD);
}

#[test]
fn test_save_load_roundtrip() {
    let rom = create_test_rom(0x13, 0x00, 0x02); // MBC3+RAM+Battery, 8KB RAM

    // First emulator instance
    let mut gb1 = GameBoy::new();
    gb1.load_rom(&rom).unwrap();

    // Enable RAM
    gb1.write_byte(0x0000, 0x0A);

    // Write test data
    for i in 0..256 {
        gb1.write_byte(0xA000 + i as u16, i as u8);
    }

    // Save RAM data
    let save_data = gb1.save_battery_ram().unwrap();

    // Second emulator instance (simulating app restart)
    let mut gb2 = GameBoy::new();
    gb2.load_rom(&rom).unwrap();

    // Load save data
    assert!(gb2.load_battery_ram(&save_data));

    // Enable RAM
    gb2.write_byte(0x0000, 0x0A);

    // Verify all data matches
    for i in 0..256 {
        assert_eq!(
            gb2.read_byte(0xA000 + i as u16),
            i as u8,
            "Mismatch at offset {:#04X}",
            i
        );
    }
}

#[test]
fn test_ram_banking() {
    let rom = create_test_rom(0x13, 0x00, 0x03); // MBC3+RAM+Battery, 32KB RAM (4 banks)
    let mut gb = GameBoy::new();
    gb.load_rom(&rom).unwrap();

    // Enable RAM
    gb.write_byte(0x0000, 0x0A);

    // Write to bank 0
    gb.write_byte(0x4000, 0x00); // Select RAM bank 0
    gb.write_byte(0xA000, 0x11);

    // Write to bank 1
    gb.write_byte(0x4000, 0x01); // Select RAM bank 1
    gb.write_byte(0xA000, 0x22);

    // Write to bank 2
    gb.write_byte(0x4000, 0x02); // Select RAM bank 2
    gb.write_byte(0xA000, 0x33);

    // Write to bank 3
    gb.write_byte(0x4000, 0x03); // Select RAM bank 3
    gb.write_byte(0xA000, 0x44);

    // Read back and verify each bank
    gb.write_byte(0x4000, 0x00);
    assert_eq!(gb.read_byte(0xA000), 0x11);

    gb.write_byte(0x4000, 0x01);
    assert_eq!(gb.read_byte(0xA000), 0x22);

    gb.write_byte(0x4000, 0x02);
    assert_eq!(gb.read_byte(0xA000), 0x33);

    gb.write_byte(0x4000, 0x03);
    assert_eq!(gb.read_byte(0xA000), 0x44);

    // Save RAM
    let save_data = gb.save_battery_ram().unwrap();

    // Verify all banks are saved correctly
    // Bank 0 starts at offset 0x0000
    // Bank 1 starts at offset 0x2000
    // Bank 2 starts at offset 0x4000
    // Bank 3 starts at offset 0x6000
    assert_eq!(save_data[0x0000], 0x11);
    assert_eq!(save_data[0x2000], 0x22);
    assert_eq!(save_data[0x4000], 0x33);
    assert_eq!(save_data[0x6000], 0x44);
}

#[test]
fn test_load_invalid_data() {
    let rom = create_test_rom(0x03, 0x00, 0x02); // MBC1+RAM+Battery, 8KB RAM
    let mut gb = GameBoy::new();
    gb.load_rom(&rom).unwrap();

    // Try to load data that's too small
    let small_data = vec![0xFF; 100];
    assert!(gb.load_battery_ram(&small_data));

    // Enable RAM and check - should only load the first 100 bytes
    gb.write_byte(0x0000, 0x0A);
    for i in 0..100 {
        assert_eq!(gb.read_byte(0xA000 + i as u16), 0xFF);
    }
    // Rest should be zeros
    assert_eq!(gb.read_byte(0xA000 + 100), 0x00);

    // Try to load data that's too large - should work but truncate
    let large_data = vec![0xAA; 0x10000];
    assert!(gb.load_battery_ram(&large_data));

    gb.write_byte(0x0000, 0x0A);
    assert_eq!(gb.read_byte(0xA000), 0xAA);
}

#[test]
fn test_load_before_rom() {
    let mut gb = GameBoy::new();

    // Try to load battery RAM before loading ROM
    let save_data = vec![0xFF; 0x2000];
    assert!(!gb.load_battery_ram(&save_data));

    // Try to save before loading ROM
    assert!(gb.save_battery_ram().is_none());
}

#[test]
fn test_cartridge_type_has_battery() {
    // Test cartridge type detection
    assert!(!CartridgeType::from_byte(0x00).has_battery()); // ROM only
    assert!(!CartridgeType::from_byte(0x01).has_battery()); // MBC1
    assert!(!CartridgeType::from_byte(0x02).has_battery()); // MBC1+RAM
    assert!(CartridgeType::from_byte(0x03).has_battery());  // MBC1+RAM+Battery

    assert!(!CartridgeType::from_byte(0x11).has_battery()); // MBC3
    assert!(!CartridgeType::from_byte(0x12).has_battery()); // MBC3+RAM
    assert!(CartridgeType::from_byte(0x13).has_battery());  // MBC3+RAM+Battery
    assert!(CartridgeType::from_byte(0x0F).has_battery());  // MBC3+Timer+Battery
    assert!(CartridgeType::from_byte(0x10).has_battery());  // MBC3+Timer+RAM+Battery

    assert!(!CartridgeType::from_byte(0x19).has_battery()); // MBC5
    assert!(!CartridgeType::from_byte(0x1A).has_battery()); // MBC5+RAM
    assert!(CartridgeType::from_byte(0x1B).has_battery());  // MBC5+RAM+Battery
}
