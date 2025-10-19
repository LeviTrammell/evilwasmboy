/// Cartridge handling - ROM header parsing and Memory Bank Controllers (MBC)
///
/// GameBoy cartridges contain:
/// - ROM (read-only code/data)
/// - Optional RAM (battery-backed save data)
/// - Memory Bank Controller (MBC) chip for bank switching
///
/// ROM Header (0x0100-0x014F):
/// - 0x0147: Cartridge type (MBC1, MBC3, MBC5, etc.)
/// - 0x0148: ROM size
/// - 0x0149: RAM size
/// - 0x014D: Header checksum

use crate::{Error, Result};

/// Cartridge types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CartridgeType {
    RomOnly,
    Mbc1,
    Mbc1Ram,
    Mbc1RamBattery,
    Mbc3,
    Mbc3Ram,
    Mbc3RamBattery,
    Mbc3TimerBattery,
    Mbc3TimerRamBattery,
    Mbc5,
    Mbc5Ram,
    Mbc5RamBattery,
    Unknown(u8),
}

impl CartridgeType {
    pub fn from_byte(byte: u8) -> Self {
        match byte {
            0x00 => CartridgeType::RomOnly,
            0x01 => CartridgeType::Mbc1,
            0x02 => CartridgeType::Mbc1Ram,
            0x03 => CartridgeType::Mbc1RamBattery,
            0x0F => CartridgeType::Mbc3TimerBattery,
            0x10 => CartridgeType::Mbc3TimerRamBattery,
            0x11 => CartridgeType::Mbc3,
            0x12 => CartridgeType::Mbc3Ram,
            0x13 => CartridgeType::Mbc3RamBattery,
            0x19 => CartridgeType::Mbc5,
            0x1A => CartridgeType::Mbc5Ram,
            0x1B => CartridgeType::Mbc5RamBattery,
            _ => CartridgeType::Unknown(byte),
        }
    }

    pub fn has_ram(&self) -> bool {
        matches!(
            self,
            CartridgeType::Mbc1Ram
                | CartridgeType::Mbc1RamBattery
                | CartridgeType::Mbc3Ram
                | CartridgeType::Mbc3RamBattery
                | CartridgeType::Mbc3TimerRamBattery
                | CartridgeType::Mbc5Ram
                | CartridgeType::Mbc5RamBattery
        )
    }

    pub fn has_battery(&self) -> bool {
        matches!(
            self,
            CartridgeType::Mbc1RamBattery
                | CartridgeType::Mbc3RamBattery
                | CartridgeType::Mbc3TimerBattery
                | CartridgeType::Mbc3TimerRamBattery
                | CartridgeType::Mbc5RamBattery
        )
    }
}

/// Cartridge with ROM data and banking logic
#[derive(Debug)]
pub struct Cartridge {
    /// ROM data (all banks)
    rom: Vec<u8>,

    /// External RAM (if present)
    ram: Vec<u8>,

    /// Cartridge type
    cart_type: CartridgeType,

    /// Number of ROM banks (each 16KB)
    pub rom_banks: usize,

    /// Number of RAM banks (each 8KB)
    pub ram_banks: usize,

    /// MBC state
    mbc: Box<dyn MemoryBankController>,
}

impl Cartridge {
    /// Load ROM and create appropriate cartridge
    pub fn new(rom_data: &[u8]) -> Result<Self> {
        if rom_data.len() < 0x150 {
            return Err(Error::InvalidRom("ROM too small".into()));
        }

        // Parse header
        let cart_type = CartridgeType::from_byte(rom_data[0x0147]);
        let rom_size = rom_data[0x0148];
        let ram_size = rom_data[0x0149];

        // Calculate ROM banks (each 16KB)
        let rom_banks = match rom_size {
            0x00 => 2,   // 32KB (no banking)
            0x01 => 4,   // 64KB
            0x02 => 8,   // 128KB
            0x03 => 16,  // 256KB
            0x04 => 32,  // 512KB
            0x05 => 64,  // 1MB
            0x06 => 128, // 2MB
            0x07 => 256, // 4MB
            0x08 => 512, // 8MB
            _ => {
                return Err(Error::InvalidRom(format!(
                    "Unknown ROM size: {:#02X}",
                    rom_size
                )))
            }
        };

        // Calculate RAM banks (each 8KB)
        let ram_banks = match ram_size {
            0x00 => 0, // No RAM
            0x01 => 1, // 2KB (we'll use 8KB anyway)
            0x02 => 1, // 8KB
            0x03 => 4, // 32KB (4 banks)
            0x04 => 16, // 128KB (16 banks)
            0x05 => 8, // 64KB (8 banks)
            _ => {
                return Err(Error::InvalidRom(format!(
                    "Unknown RAM size: {:#02X}",
                    ram_size
                )))
            }
        };

        debug!(
            "Cartridge: type={:?}, ROM={}KB ({} banks), RAM={}KB ({} banks)",
            cart_type,
            (rom_banks * 16),
            rom_banks,
            (ram_banks * 8),
            ram_banks
        );

        // Validate ROM data size
        let expected_rom_size = rom_banks * 16 * 1024;
        if rom_data.len() < expected_rom_size {
            debug!(
                "Warning: ROM file smaller than expected ({} < {}), padding with zeros",
                rom_data.len(),
                expected_rom_size
            );
        }

        // Copy ROM data and pad if necessary
        let mut rom = vec![0; expected_rom_size];
        let copy_size = rom_data.len().min(expected_rom_size);
        rom[..copy_size].copy_from_slice(&rom_data[..copy_size]);

        // Allocate RAM if needed
        let ram = if ram_banks > 0 {
            vec![0; ram_banks * 8 * 1024]
        } else {
            Vec::new()
        };

        // Create appropriate MBC
        let mbc: Box<dyn MemoryBankController> = match cart_type {
            CartridgeType::RomOnly => Box::new(NoMbc::new()),
            CartridgeType::Mbc1 | CartridgeType::Mbc1Ram | CartridgeType::Mbc1RamBattery => {
                Box::new(Mbc1::new(rom_banks, ram_banks))
            }
            CartridgeType::Mbc3
            | CartridgeType::Mbc3Ram
            | CartridgeType::Mbc3RamBattery
            | CartridgeType::Mbc3TimerBattery
            | CartridgeType::Mbc3TimerRamBattery => Box::new(Mbc3::new(rom_banks, ram_banks)),
            CartridgeType::Mbc5 | CartridgeType::Mbc5Ram | CartridgeType::Mbc5RamBattery => {
                Box::new(Mbc5::new(rom_banks, ram_banks))
            }
            CartridgeType::Unknown(byte) => {
                return Err(Error::UnsupportedCartridgeType(byte));
            }
        };

        Ok(Self {
            rom,
            ram,
            cart_type,
            rom_banks,
            ram_banks,
            mbc,
        })
    }

    /// Read byte from ROM or RAM
    pub fn read_byte(&self, addr: u16) -> u8 {
        match addr {
            // ROM Bank 0 (fixed)
            0x0000..=0x3FFF => {
                let index = addr as usize;
                self.rom[index]
            }
            // ROM Bank 1-N (switchable)
            0x4000..=0x7FFF => {
                let bank = self.mbc.rom_bank();
                let index = (bank * 0x4000) + ((addr - 0x4000) as usize);
                if index < self.rom.len() {
                    self.rom[index]
                } else {
                    0xFF
                }
            }
            // External RAM
            0xA000..=0xBFFF => {
                if !self.mbc.ram_enabled() {
                    return 0xFF;
                }
                if self.ram.is_empty() {
                    return 0xFF;
                }
                let bank = self.mbc.ram_bank();
                let index = (bank * 0x2000) + ((addr - 0xA000) as usize);
                if index < self.ram.len() {
                    self.ram[index]
                } else {
                    0xFF
                }
            }
            _ => 0xFF,
        }
    }

    /// Write byte to ROM (for banking) or RAM
    pub fn write_byte(&mut self, addr: u16, value: u8) {
        match addr {
            // MBC control registers
            0x0000..=0x7FFF => {
                self.mbc.write_control(addr, value);
            }
            // External RAM
            0xA000..=0xBFFF => {
                if !self.mbc.ram_enabled() {
                    return;
                }
                if self.ram.is_empty() {
                    return;
                }
                let bank = self.mbc.ram_bank();
                let index = (bank * 0x2000) + ((addr - 0xA000) as usize);
                if index < self.ram.len() {
                    self.ram[index] = value;
                }
            }
            _ => {}
        }
    }

    /// Get cartridge type
    pub fn cart_type(&self) -> CartridgeType {
        self.cart_type
    }

    /// Get RAM data (for saving)
    pub fn ram_data(&self) -> &[u8] {
        &self.ram
    }

    /// Load RAM data (from save file)
    pub fn load_ram_data(&mut self, data: &[u8]) {
        let copy_size = data.len().min(self.ram.len());
        if copy_size > 0 {
            self.ram[..copy_size].copy_from_slice(&data[..copy_size]);
        }
    }
}

/// Memory Bank Controller trait
trait MemoryBankController: std::fmt::Debug {
    /// Get current ROM bank number
    fn rom_bank(&self) -> usize;

    /// Get current RAM bank number
    fn ram_bank(&self) -> usize;

    /// Check if RAM is enabled
    fn ram_enabled(&self) -> bool;

    /// Write to MBC control register
    fn write_control(&mut self, addr: u16, value: u8);
}

/// No MBC (simple 32KB ROMs)
#[derive(Debug)]
struct NoMbc;

impl NoMbc {
    fn new() -> Self {
        Self
    }
}

impl MemoryBankController for NoMbc {
    fn rom_bank(&self) -> usize {
        1
    }

    fn ram_bank(&self) -> usize {
        0
    }

    fn ram_enabled(&self) -> bool {
        false
    }

    fn write_control(&mut self, _addr: u16, _value: u8) {
        // No banking
    }
}

/// MBC1 - Most common early MBC
#[derive(Debug)]
struct Mbc1 {
    rom_bank: usize,
    ram_bank: usize,
    ram_enabled: bool,
    banking_mode: u8, // 0 = ROM banking, 1 = RAM banking
    rom_banks: usize,
    ram_banks: usize,
}

impl Mbc1 {
    fn new(rom_banks: usize, ram_banks: usize) -> Self {
        Self {
            rom_bank: 1,
            ram_bank: 0,
            ram_enabled: false,
            banking_mode: 0,
            rom_banks,
            ram_banks,
        }
    }
}

impl MemoryBankController for Mbc1 {
    fn rom_bank(&self) -> usize {
        self.rom_bank
    }

    fn ram_bank(&self) -> usize {
        self.ram_bank
    }

    fn ram_enabled(&self) -> bool {
        self.ram_enabled
    }

    fn write_control(&mut self, addr: u16, value: u8) {
        match addr {
            // RAM Enable (0x0000-0x1FFF)
            0x0000..=0x1FFF => {
                self.ram_enabled = (value & 0x0F) == 0x0A;
            }
            // ROM Bank Number (0x2000-0x3FFF)
            0x2000..=0x3FFF => {
                let mut bank = (value & 0x1F) as usize;
                if bank == 0 {
                    bank = 1; // Bank 0 is not selectable
                }
                self.rom_bank = (self.rom_bank & 0x60) | bank;
                self.rom_bank %= self.rom_banks;
            }
            // RAM Bank Number / Upper ROM Bank (0x4000-0x5FFF)
            0x4000..=0x5FFF => {
                let bank = (value & 0x03) as usize;
                if self.banking_mode == 0 {
                    // ROM banking mode - use as upper bits of ROM bank
                    self.rom_bank = (self.rom_bank & 0x1F) | (bank << 5);
                    self.rom_bank %= self.rom_banks;
                } else {
                    // RAM banking mode
                    self.ram_bank = bank % self.ram_banks.max(1);
                }
            }
            // Banking Mode Select (0x6000-0x7FFF)
            0x6000..=0x7FFF => {
                self.banking_mode = value & 0x01;
            }
            _ => {}
        }
    }
}

/// MBC3 - Used by Pokemon and other games with RTC
#[derive(Debug)]
struct Mbc3 {
    rom_bank: usize,
    ram_bank: usize,
    ram_enabled: bool,
    rom_banks: usize,
    ram_banks: usize,
}

impl Mbc3 {
    fn new(rom_banks: usize, ram_banks: usize) -> Self {
        Self {
            rom_bank: 1,
            ram_bank: 0,
            ram_enabled: false,
            rom_banks,
            ram_banks,
        }
    }
}

impl MemoryBankController for Mbc3 {
    fn rom_bank(&self) -> usize {
        self.rom_bank
    }

    fn ram_bank(&self) -> usize {
        self.ram_bank
    }

    fn ram_enabled(&self) -> bool {
        self.ram_enabled
    }

    fn write_control(&mut self, addr: u16, value: u8) {
        match addr {
            // RAM Enable (0x0000-0x1FFF)
            0x0000..=0x1FFF => {
                self.ram_enabled = (value & 0x0F) == 0x0A;
            }
            // ROM Bank Number (0x2000-0x3FFF)
            0x2000..=0x3FFF => {
                let mut bank = (value & 0x7F) as usize;
                if bank == 0 {
                    bank = 1;
                }
                self.rom_bank = bank % self.rom_banks;
            }
            // RAM Bank Number (0x4000-0x5FFF)
            0x4000..=0x5FFF => {
                // Values 0x00-0x03 are RAM banks
                // Values 0x08-0x0C are RTC registers (not implemented yet)
                if value <= 0x03 {
                    self.ram_bank = (value as usize) % self.ram_banks.max(1);
                }
                // TODO: Implement RTC
            }
            // Latch Clock Data (0x6000-0x7FFF)
            0x6000..=0x7FFF => {
                // TODO: Implement RTC latching
            }
            _ => {}
        }
    }
}

/// MBC5 - Used by later games like Link's Awakening
#[derive(Debug)]
struct Mbc5 {
    rom_bank: usize,
    ram_bank: usize,
    ram_enabled: bool,
    rom_banks: usize,
    ram_banks: usize,
}

impl Mbc5 {
    fn new(rom_banks: usize, ram_banks: usize) -> Self {
        Self {
            rom_bank: 1,
            ram_bank: 0,
            ram_enabled: false,
            rom_banks,
            ram_banks,
        }
    }
}

impl MemoryBankController for Mbc5 {
    fn rom_bank(&self) -> usize {
        self.rom_bank
    }

    fn ram_bank(&self) -> usize {
        self.ram_bank
    }

    fn ram_enabled(&self) -> bool {
        self.ram_enabled
    }

    fn write_control(&mut self, addr: u16, value: u8) {
        match addr {
            // RAM Enable (0x0000-0x1FFF)
            0x0000..=0x1FFF => {
                self.ram_enabled = (value & 0x0F) == 0x0A;
            }
            // ROM Bank Number (lower 8 bits) (0x2000-0x2FFF)
            0x2000..=0x2FFF => {
                self.rom_bank = (self.rom_bank & 0x100) | (value as usize);
                self.rom_bank %= self.rom_banks;
            }
            // ROM Bank Number (9th bit) (0x3000-0x3FFF)
            0x3000..=0x3FFF => {
                self.rom_bank = (self.rom_bank & 0xFF) | (((value & 0x01) as usize) << 8);
                self.rom_bank %= self.rom_banks;
            }
            // RAM Bank Number (0x4000-0x5FFF)
            0x4000..=0x5FFF => {
                self.ram_bank = (value & 0x0F) as usize;
                if self.ram_banks > 0 {
                    self.ram_bank %= self.ram_banks;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cartridge_type_detection() {
        assert_eq!(CartridgeType::from_byte(0x00), CartridgeType::RomOnly);
        assert_eq!(CartridgeType::from_byte(0x01), CartridgeType::Mbc1);
        assert_eq!(CartridgeType::from_byte(0x13), CartridgeType::Mbc3RamBattery);
        assert_eq!(CartridgeType::from_byte(0x1B), CartridgeType::Mbc5RamBattery);
    }

    #[test]
    fn test_rom_only_cartridge() {
        // Create minimal ROM with header
        let mut rom = vec![0; 0x8000]; // 32KB
        rom[0x0147] = 0x00; // ROM only
        rom[0x0148] = 0x00; // 32KB
        rom[0x0149] = 0x00; // No RAM

        let cart = Cartridge::new(&rom).unwrap();
        assert_eq!(cart.cart_type(), CartridgeType::RomOnly);
        assert_eq!(cart.rom_banks, 2);
        assert_eq!(cart.ram_banks, 0);
    }

    #[test]
    fn test_mbc1_banking() {
        let mut rom = vec![0; 0x80000]; // 512KB (32 banks)
        rom[0x0147] = 0x01; // MBC1
        rom[0x0148] = 0x04; // 512KB
        rom[0x0149] = 0x00; // No RAM

        let mut cart = Cartridge::new(&rom).unwrap();
        assert_eq!(cart.cart_type(), CartridgeType::Mbc1);

        // Initial bank should be 1
        assert_eq!(cart.mbc.rom_bank(), 1);

        // Switch to bank 5
        cart.write_byte(0x2000, 0x05);
        assert_eq!(cart.mbc.rom_bank(), 5);

        // Writing 0 should select bank 1
        cart.write_byte(0x2000, 0x00);
        assert_eq!(cart.mbc.rom_bank(), 1);
    }

    #[test]
    fn test_mbc5_banking() {
        let mut rom = vec![0; 0x100000]; // 1MB
        rom[0x0147] = 0x1B; // MBC5 + RAM + Battery
        rom[0x0148] = 0x05; // 1MB
        rom[0x0149] = 0x03; // 32KB RAM

        let mut cart = Cartridge::new(&rom).unwrap();
        assert_eq!(cart.cart_type(), CartridgeType::Mbc5RamBattery);

        // Test 9-bit ROM banking
        cart.write_byte(0x2000, 0xFF); // Lower 8 bits
        cart.write_byte(0x3000, 0x01); // 9th bit
        assert_eq!(cart.mbc.rom_bank(), 0x1FF % 64); // Should wrap to valid bank
    }

    #[test]
    fn test_ram_enable() {
        let mut rom = vec![0; 0x8000];
        rom[0x0147] = 0x03; // MBC1 + RAM + Battery
        rom[0x0148] = 0x00; // 32KB
        rom[0x0149] = 0x02; // 8KB RAM

        let mut cart = Cartridge::new(&rom).unwrap();

        // RAM should be disabled by default
        assert!(!cart.mbc.ram_enabled());

        // Enable RAM
        cart.write_byte(0x0000, 0x0A);
        assert!(cart.mbc.ram_enabled());

        // Disable RAM
        cart.write_byte(0x0000, 0x00);
        assert!(!cart.mbc.ram_enabled());
    }
}
