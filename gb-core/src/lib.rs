#[macro_use]
extern crate log;

pub mod cartridge;
pub mod cpu;
pub mod joypad;
pub mod mmu;
pub mod ppu;
pub mod registers;

// WASM bindings (only for wasm32 target)
#[cfg(target_arch = "wasm32")]
pub mod wasm;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidRom(String),
    InvalidChecksum,
    UnsupportedCartridgeType(u8),
    IoError(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidRom(msg) => write!(f, "Invalid ROM: {}", msg),
            Error::InvalidChecksum => write!(f, "ROM checksum verification failed"),
            Error::UnsupportedCartridgeType(t) => write!(f, "Unsupported cartridge type: {:#02X}", t),
            Error::IoError(msg) => write!(f, "I/O error: {}", msg),
        }
    }
}

impl std::error::Error for Error {}

/// GameBoy emulator main interface
pub struct GameBoy {
    pub cpu: cpu::Cpu,
}

impl GameBoy {
    /// Create a new GameBoy instance
    pub fn new() -> Self {
        Self {
            cpu: cpu::Cpu::new(),
        }
    }

    /// Load a ROM from bytes
    pub fn load_rom(&mut self, rom_data: &[u8]) -> Result<()> {
        self.cpu.mmu.load_rom(rom_data)?;

        // Initialize CPU state as if boot ROM just finished
        // These are the register values after DMG boot ROM
        self.cpu.regs.pc = 0x0100;
        self.cpu.regs.sp = 0xFFFE;
        self.cpu.regs.set_af(0x01B0); // A=01, F=B0 (Z=1, N=0, H=1, C=1)
        self.cpu.regs.set_bc(0x0013);
        self.cpu.regs.set_de(0x00D8);
        self.cpu.regs.set_hl(0x014D);

        // Initialize some hardware registers
        self.cpu.mmu.write_byte(0xFF05, 0x00); // TIMA
        self.cpu.mmu.write_byte(0xFF06, 0x00); // TMA
        self.cpu.mmu.write_byte(0xFF07, 0x00); // TAC
        self.cpu.mmu.write_byte(0xFF10, 0x80); // NR10
        self.cpu.mmu.write_byte(0xFF11, 0xBF); // NR11
        self.cpu.mmu.write_byte(0xFF12, 0xF3); // NR12
        self.cpu.mmu.write_byte(0xFF14, 0xBF); // NR14
        self.cpu.mmu.write_byte(0xFF16, 0x3F); // NR21
        self.cpu.mmu.write_byte(0xFF17, 0x00); // NR22
        self.cpu.mmu.write_byte(0xFF19, 0xBF); // NR24
        self.cpu.mmu.write_byte(0xFF1A, 0x7F); // NR30
        self.cpu.mmu.write_byte(0xFF1B, 0xFF); // NR31
        self.cpu.mmu.write_byte(0xFF1C, 0x9F); // NR32
        self.cpu.mmu.write_byte(0xFF1E, 0xBF); // NR33
        self.cpu.mmu.write_byte(0xFF20, 0xFF); // NR41
        self.cpu.mmu.write_byte(0xFF21, 0x00); // NR42
        self.cpu.mmu.write_byte(0xFF22, 0x00); // NR43
        self.cpu.mmu.write_byte(0xFF23, 0xBF); // NR44
        self.cpu.mmu.write_byte(0xFF24, 0x77); // NR50
        self.cpu.mmu.write_byte(0xFF25, 0xF3); // NR51
        self.cpu.mmu.write_byte(0xFF26, 0xF1); // NR52
        self.cpu.mmu.write_byte(0xFF40, 0x93); // LCDC - Enable LCD, BG, and Sprites
        self.cpu.mmu.write_byte(0xFF42, 0x00); // SCY
        self.cpu.mmu.write_byte(0xFF43, 0x00); // SCX
        self.cpu.mmu.write_byte(0xFF45, 0x00); // LYC
        self.cpu.mmu.write_byte(0xFF47, 0xFC); // BGP
        self.cpu.mmu.write_byte(0xFF48, 0xE4); // OBP0 - Standard palette (11100100)
        self.cpu.mmu.write_byte(0xFF49, 0xE4); // OBP1 - Standard palette (11100100)
        self.cpu.mmu.write_byte(0xFF4A, 0x00); // WY
        self.cpu.mmu.write_byte(0xFF4B, 0x00); // WX
        self.cpu.mmu.write_byte(0xFFFF, 0x00); // IE

        Ok(())
    }

    /// Execute one instruction and return cycle count
    pub fn step(&mut self) -> u32 {
        self.cpu.step()
    }

    /// Execute for a specific number of cycles
    pub fn step_cycles(&mut self, cycles: u32) -> u32 {
        let mut total = 0;
        while total < cycles {
            total += self.step();
        }
        total
    }

    /// Reset the emulator to initial state
    pub fn reset(&mut self) {
        self.cpu.reset();
    }

    /// Read a byte from memory (for testing/debugging)
    pub fn read_byte(&self, addr: u16) -> u8 {
        self.cpu.mmu.read_byte(addr)
    }

    /// Write a byte to memory (for testing/debugging)
    pub fn write_byte(&mut self, addr: u16, value: u8) {
        self.cpu.mmu.write_byte(addr, value);
    }

    /// Get reference to the frame buffer (160×144 RGB)
    /// Each pixel is 3 bytes (R, G, B)
    pub fn frame_buffer(&self) -> &[u8; 160 * 144 * 3] {
        self.cpu.mmu.ppu.frame_buffer()
    }

    /// Press a button
    pub fn press_button(&mut self, button: joypad::Button) {
        self.cpu.mmu.joypad.set_button(button, true);
        // Set joypad interrupt (bit 4 of IF register)
        self.cpu.mmu.write_byte(0xFF0F, self.cpu.mmu.read_byte(0xFF0F) | 0x10);
    }

    /// Release a button
    pub fn release_button(&mut self, button: joypad::Button) {
        self.cpu.mmu.joypad.set_button(button, false);
    }

    /// Set button state (pressed or released)
    pub fn set_button(&mut self, button: joypad::Button, pressed: bool) {
        if pressed {
            self.press_button(button);
        } else {
            self.release_button(button);
        }
    }

    /// Export frame buffer as PNG (requires "image-export" feature)
    #[cfg(feature = "image-export")]
    pub fn screenshot_png(&self) -> Result<Vec<u8>> {
        use image::{ImageBuffer, Rgb, codecs::png::PngEncoder};
        use std::io::Cursor;

        let buffer = self.frame_buffer();

        // Create an ImageBuffer from the frame buffer
        let img = ImageBuffer::<Rgb<u8>, _>::from_fn(160, 144, |x, y| {
            let offset = ((y * 160 + x) * 3) as usize;
            Rgb([buffer[offset], buffer[offset + 1], buffer[offset + 2]])
        });

        // Encode to PNG
        let mut png_data = Cursor::new(Vec::new());
        let encoder = PngEncoder::new(&mut png_data);
        img.write_with_encoder(encoder)
            .map_err(|e| Error::IoError(format!("Failed to encode PNG: {}", e)))?;

        Ok(png_data.into_inner())
    }

    /// Check if the current cartridge has battery-backed RAM
    /// Returns true for cartridges like MBC1+RAM+Battery, MBC3+RAM+Battery, etc.
    pub fn has_battery(&self) -> bool {
        self.cpu.mmu.has_battery()
    }

    /// Get the battery-backed RAM data for saving
    /// Returns None if no cartridge is loaded or if cartridge has no battery
    /// Returns an empty Vec if cartridge has battery but no RAM
    pub fn save_battery_ram(&self) -> Option<Vec<u8>> {
        self.cpu.mmu.save_battery_ram()
    }

    /// Load battery-backed RAM data from a save file
    /// This should be called after load_rom() to restore save data
    /// Returns true if data was successfully loaded
    pub fn load_battery_ram(&mut self, data: &[u8]) -> bool {
        self.cpu.mmu.load_battery_ram(data)
    }
}

impl Default for GameBoy {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gameboy_creation() {
        let gb = GameBoy::new();
        assert_eq!(gb.cpu.regs.pc, 0x0000);
    }

    #[test]
    fn test_memory_access() {
        let mut gb = GameBoy::new();
        gb.write_byte(0xC000, 0x42);
        assert_eq!(gb.read_byte(0xC000), 0x42);
    }
}
