use crate::{cartridge::Cartridge, joypad::Joypad, ppu::Ppu, Result};

/// Memory Management Unit
///
/// GameBoy memory map:
/// 0x0000-0x3FFF: ROM Bank 0 (fixed)
/// 0x4000-0x7FFF: ROM Bank 1-N (switchable)
/// 0x8000-0x9FFF: VRAM
/// 0xA000-0xBFFF: External RAM
/// 0xC000-0xDFFF: Work RAM
/// 0xE000-0xFDFF: Echo RAM (mirror of 0xC000-0xDDFF)
/// 0xFE00-0xFE9F: OAM (Sprite Attribute Table)
/// 0xFEA0-0xFEFF: Unusable
/// 0xFF00-0xFF7F: I/O Registers
/// 0xFF80-0xFFFE: HRAM
/// 0xFFFF: Interrupt Enable Register
#[derive(Debug)]
pub struct Mmu {
    cartridge: Option<Cartridge>, // Cartridge with ROM and MBC
    wram: [u8; 0x2000],     // 8KB Work RAM
    hram: [u8; 0x7F],       // High RAM
    io_registers: [u8; 0x80], // I/O registers
    ie_register: u8,        // Interrupt Enable register (0xFFFF)
    if_register: u8,        // Interrupt Flag register (0xFF0F)

    // Serial port (for test ROM output)
    pub serial_data: u8,    // 0xFF01
    pub serial_control: u8, // 0xFF02
    pub serial_output: Vec<u8>, // Captured serial output

    // Timer registers
    timer_div: u8,          // 0xFF04 - Divider Register
    timer_tima: u8,         // 0xFF05 - Timer Counter
    timer_tma: u8,          // 0xFF06 - Timer Modulo
    timer_tac: u8,          // 0xFF07 - Timer Control
    div_counter: u16,       // Internal counter for DIV
    tima_counter: u16,      // Internal counter for TIMA

    // PPU (Picture Processing Unit)
    pub ppu: Ppu,

    // Joypad / Input
    pub joypad: Joypad,
}

impl Mmu {
    pub fn new() -> Self {
        Self {
            cartridge: None,
            wram: [0; 0x2000],
            hram: [0; 0x7F],
            io_registers: [0; 0x80],
            ie_register: 0,
            if_register: 0,
            serial_data: 0,
            serial_control: 0,
            serial_output: Vec::new(),
            timer_div: 0,
            timer_tima: 0,
            timer_tma: 0,
            timer_tac: 0,
            div_counter: 0,
            tima_counter: 0,
            ppu: Ppu::new(),
            joypad: Joypad::new(),
        }
    }

    /// Load ROM data and create cartridge
    pub fn load_rom(&mut self, data: &[u8]) -> Result<()> {
        let cartridge = Cartridge::new(data)?;
        debug!(
            "Loaded cartridge: {:?}, {} ROM banks, {} RAM banks",
            cartridge.cart_type(),
            cartridge.rom_banks,
            cartridge.ram_banks
        );
        self.cartridge = Some(cartridge);
        Ok(())
    }

    /// Read a byte from memory
    #[inline]
    pub fn read_byte(&self, addr: u16) -> u8 {
        match addr {
            // ROM and External RAM (handled by cartridge)
            0x0000..=0x7FFF | 0xA000..=0xBFFF => {
                if let Some(ref cartridge) = self.cartridge {
                    cartridge.read_byte(addr)
                } else {
                    0xFF
                }
            }
            // VRAM
            0x8000..=0x9FFF => self.ppu.vram[(addr - 0x8000) as usize],
            // Work RAM
            0xC000..=0xDFFF => self.wram[(addr - 0xC000) as usize],
            // Echo RAM (mirror of 0xC000-0xDDFF)
            0xE000..=0xFDFF => self.wram[(addr - 0xE000) as usize],
            // OAM
            0xFE00..=0xFE9F => self.ppu.oam[(addr - 0xFE00) as usize],
            // Unusable
            0xFEA0..=0xFEFF => 0xFF,
            // I/O Registers
            0xFF00..=0xFF7F => self.read_io_register(addr),
            // HRAM
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            // Interrupt Enable
            0xFFFF => self.ie_register,
        }
    }

    /// Write a byte to memory
    #[inline]
    pub fn write_byte(&mut self, addr: u16, value: u8) {
        match addr {
            // ROM and External RAM (handled by cartridge)
            0x0000..=0x7FFF | 0xA000..=0xBFFF => {
                if let Some(ref mut cartridge) = self.cartridge {
                    cartridge.write_byte(addr, value);
                }
            }
            // VRAM
            0x8000..=0x9FFF => self.ppu.vram[(addr - 0x8000) as usize] = value,
            // Work RAM
            0xC000..=0xDFFF => self.wram[(addr - 0xC000) as usize] = value,
            // Echo RAM (mirror of 0xC000-0xDDFF)
            0xE000..=0xFDFF => self.wram[(addr - 0xE000) as usize] = value,
            // OAM
            0xFE00..=0xFE9F => self.ppu.oam[(addr - 0xFE00) as usize] = value,
            // Unusable
            0xFEA0..=0xFEFF => {
                debug!("Write to unusable memory ignored: {:#06X}", addr);
            }
            // I/O Registers
            0xFF00..=0xFF7F => self.write_io_register(addr, value),
            // HRAM
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = value,
            // Interrupt Enable
            0xFFFF => self.ie_register = value,
        }
    }

    /// Read from I/O register
    fn read_io_register(&self, addr: u16) -> u8 {
        match addr {
            0xFF00 => self.joypad.read(), // Joypad
            0xFF01 => self.serial_data,
            0xFF02 => self.serial_control,
            0xFF04 => self.timer_div,
            0xFF05 => self.timer_tima,
            0xFF06 => self.timer_tma,
            0xFF07 => self.timer_tac,
            0xFF0F => self.if_register, // Interrupt Flag
            // PPU registers
            0xFF40 => self.ppu.lcdc,
            0xFF41 => self.ppu.stat,
            0xFF42 => self.ppu.scy,
            0xFF43 => self.ppu.scx,
            0xFF44 => self.ppu.ly,
            0xFF45 => self.ppu.lyc,
            0xFF47 => self.ppu.bgp,
            0xFF48 => self.ppu.obp0,
            0xFF49 => self.ppu.obp1,
            0xFF4A => self.ppu.wy,
            0xFF4B => self.ppu.wx,
            _ => {
                let offset = (addr - 0xFF00) as usize;
                if offset < self.io_registers.len() {
                    self.io_registers[offset]
                } else {
                    0xFF
                }
            }
        }
    }

    /// Write to I/O register
    fn write_io_register(&mut self, addr: u16, value: u8) {
        match addr {
            0xFF00 => self.joypad.write(value), // Joypad
            0xFF01 => {
                self.serial_data = value;
            }
            0xFF02 => {
                self.serial_control = value;
                // When transfer is requested (bit 7 set), capture the data
                if (value & 0x80) != 0 {
                    self.serial_output.push(self.serial_data);
                    // Clear transfer flag after "transfer"
                    self.serial_control &= !0x80;
                }
            }
            0xFF46 => {
                // DMA Transfer - Copy 160 bytes from XX00-XX9F to OAM (FE00-FE9F)
                // Value is the high byte of source address
                self.dma_transfer(value);
            }
            0xFF04 => {
                // Writing any value to DIV resets it to 0
                self.timer_div = 0;
                self.div_counter = 0;
            }
            0xFF05 => {
                self.timer_tima = value;
            }
            0xFF06 => {
                self.timer_tma = value;
            }
            0xFF07 => {
                self.timer_tac = value & 0x07;
            }
            0xFF0F => {
                self.if_register = value; // Interrupt Flag
            }
            // PPU registers
            0xFF40 => self.ppu.lcdc = value,
            0xFF41 => {
                // STAT register - bits 0-2 are read-only (PPU mode)
                self.ppu.stat = (value & 0xF8) | (self.ppu.stat & 0x07);
            }
            0xFF42 => self.ppu.scy = value,
            0xFF43 => self.ppu.scx = value,
            0xFF44 => {} // LY is read-only
            0xFF45 => self.ppu.lyc = value,
            0xFF47 => self.ppu.bgp = value,
            0xFF48 => self.ppu.obp0 = value,
            0xFF49 => self.ppu.obp1 = value,
            0xFF4A => self.ppu.wy = value,
            0xFF4B => self.ppu.wx = value,
            _ => {
                let offset = (addr - 0xFF00) as usize;
                if offset < self.io_registers.len() {
                    self.io_registers[offset] = value;
                }
            }
        }
    }

    /// Read 16-bit word (little-endian)
    #[inline]
    pub fn read_word(&self, addr: u16) -> u16 {
        let low = self.read_byte(addr) as u16;
        let high = self.read_byte(addr.wrapping_add(1)) as u16;
        (high << 8) | low
    }

    /// Write 16-bit word (little-endian)
    #[inline]
    pub fn write_word(&mut self, addr: u16, value: u16) {
        self.write_byte(addr, (value & 0xFF) as u8);
        self.write_byte(addr.wrapping_add(1), (value >> 8) as u8);
    }

    /// Get serial output as string (for test ROM output)
    pub fn serial_output_string(&self) -> String {
        String::from_utf8_lossy(&self.serial_output).to_string()
    }

    /// Clear serial output buffer
    pub fn clear_serial_output(&mut self) {
        self.serial_output.clear();
    }

    /// Update timer (called every CPU cycle)
    pub fn update_timer(&mut self, cycles: u32) {
        // Update DIV (increments at 16384 Hz, every 256 cycles)
        self.div_counter = self.div_counter.wrapping_add(cycles as u16);
        if self.div_counter >= 256 {
            self.div_counter -= 256;
            self.timer_div = self.timer_div.wrapping_add(1);
        }

        // Update TIMA if timer is enabled
        if (self.timer_tac & 0x04) != 0 {
            let freq = match self.timer_tac & 0x03 {
                0 => 1024, // 4096 Hz
                1 => 16,   // 262144 Hz
                2 => 64,   // 65536 Hz
                3 => 256,  // 16384 Hz
                _ => unreachable!(),
            };

            self.tima_counter = self.tima_counter.wrapping_add(cycles as u16);
            while self.tima_counter >= freq {
                self.tima_counter -= freq;
                let (new_tima, overflow) = self.timer_tima.overflowing_add(1);
                self.timer_tima = new_tima;

                if overflow {
                    // Timer overflow - set interrupt and reload from TMA
                    self.timer_tima = self.timer_tma;
                    self.if_register |= 0x04; // Set timer interrupt flag (bit 2)
                }
            }
        }
    }

    /// Update PPU (called every CPU cycle)
    /// Returns true if entering V-Blank (frame complete)
    pub fn update_ppu(&mut self, cycles: u32) -> bool {
        let entered_vblank = self.ppu.step(cycles);

        // Set V-Blank interrupt flag if entering V-Blank
        if entered_vblank {
            self.if_register |= 0x01; // Set V-Blank interrupt flag (bit 0)
        }

        entered_vblank
    }

    /// Perform DMA transfer to OAM
    /// Copies 160 bytes from source address (value * 0x100) to OAM
    fn dma_transfer(&mut self, source_high: u8) {
        let source_addr = (source_high as u16) << 8;

        // Copy 160 bytes (0xA0) from source to OAM
        for i in 0..0xA0 {
            let byte = self.read_byte(source_addr + i);
            self.ppu.oam[i as usize] = byte;
        }
    }

    /// Check if the current cartridge has battery-backed RAM
    pub fn has_battery(&self) -> bool {
        self.cartridge
            .as_ref()
            .map(|cart| cart.cart_type().has_battery())
            .unwrap_or(false)
    }

    /// Save battery-backed RAM data
    /// Returns None if no cartridge is loaded or cartridge has no battery
    pub fn save_battery_ram(&self) -> Option<Vec<u8>> {
        if let Some(ref cartridge) = self.cartridge {
            if cartridge.cart_type().has_battery() {
                return Some(cartridge.ram_data().to_vec());
            }
        }
        None
    }

    /// Load battery-backed RAM data from save file
    /// Returns true if data was successfully loaded
    pub fn load_battery_ram(&mut self, data: &[u8]) -> bool {
        if let Some(ref mut cartridge) = self.cartridge {
            if cartridge.cart_type().has_battery() {
                cartridge.load_ram_data(data);
                return true;
            }
        }
        false
    }
}

impl Default for Mmu {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_read_write() {
        let mut mmu = Mmu::new();

        // Test WRAM
        mmu.write_byte(0xC000, 0x42);
        assert_eq!(mmu.read_byte(0xC000), 0x42);

        // Test echo RAM
        mmu.write_byte(0xE000, 0x43);
        assert_eq!(mmu.read_byte(0xC000), 0x43);
    }

    #[test]
    fn test_serial_output() {
        let mut mmu = Mmu::new();

        // Write 'H' to serial
        mmu.write_byte(0xFF01, b'H');
        mmu.write_byte(0xFF02, 0x81); // Start transfer

        // Write 'i' to serial
        mmu.write_byte(0xFF01, b'i');
        mmu.write_byte(0xFF02, 0x81);

        assert_eq!(mmu.serial_output_string(), "Hi");
    }

    #[test]
    fn test_word_operations() {
        let mut mmu = Mmu::new();

        mmu.write_word(0xC000, 0x1234);
        assert_eq!(mmu.read_word(0xC000), 0x1234);
        assert_eq!(mmu.read_byte(0xC000), 0x34); // Little-endian
        assert_eq!(mmu.read_byte(0xC001), 0x12);
    }
}
