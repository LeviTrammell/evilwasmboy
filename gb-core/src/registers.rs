/// CPU Flags register
#[derive(Debug, Clone, Copy, Default)]
pub struct Flags {
    pub zero: bool,      // Z flag
    pub subtract: bool,  // N flag
    pub half_carry: bool, // H flag
    pub carry: bool,     // C flag
}

impl Flags {
    pub fn new() -> Self {
        Self::default()
    }

    /// Convert flags to u8 format (as stored in F register)
    pub fn to_u8(&self) -> u8 {
        (if self.zero { 0b1000_0000 } else { 0 })
            | (if self.subtract { 0b0100_0000 } else { 0 })
            | (if self.half_carry { 0b0010_0000 } else { 0 })
            | (if self.carry { 0b0001_0000 } else { 0 })
    }

    /// Load flags from u8 format
    pub fn from_u8(value: u8) -> Self {
        Self {
            zero: (value & 0b1000_0000) != 0,
            subtract: (value & 0b0100_0000) != 0,
            half_carry: (value & 0b0010_0000) != 0,
            carry: (value & 0b0001_0000) != 0,
        }
    }
}

/// CPU Registers
#[derive(Debug, Clone)]
pub struct Registers {
    // 8-bit registers
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub f: Flags,

    // 16-bit registers
    pub sp: u16, // Stack pointer
    pub pc: u16, // Program counter
}

impl Registers {
    pub fn new() -> Self {
        Self {
            a: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            f: Flags::new(),
            sp: 0xFFFE,
            pc: 0x0000,
        }
    }

    /// Get 16-bit register pair AF
    pub fn af(&self) -> u16 {
        ((self.a as u16) << 8) | (self.f.to_u8() as u16)
    }

    /// Set 16-bit register pair AF
    pub fn set_af(&mut self, value: u16) {
        self.a = (value >> 8) as u8;
        self.f = Flags::from_u8((value & 0xFF) as u8);
    }

    /// Get 16-bit register pair BC
    pub fn bc(&self) -> u16 {
        ((self.b as u16) << 8) | (self.c as u16)
    }

    /// Set 16-bit register pair BC
    pub fn set_bc(&mut self, value: u16) {
        self.b = (value >> 8) as u8;
        self.c = (value & 0xFF) as u8;
    }

    /// Get 16-bit register pair DE
    pub fn de(&self) -> u16 {
        ((self.d as u16) << 8) | (self.e as u16)
    }

    /// Set 16-bit register pair DE
    pub fn set_de(&mut self, value: u16) {
        self.d = (value >> 8) as u8;
        self.e = (value & 0xFF) as u8;
    }

    /// Get 16-bit register pair HL
    pub fn hl(&self) -> u16 {
        ((self.h as u16) << 8) | (self.l as u16)
    }

    /// Set 16-bit register pair HL
    pub fn set_hl(&mut self, value: u16) {
        self.h = (value >> 8) as u8;
        self.l = (value & 0xFF) as u8;
    }
}

impl Default for Registers {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flags_conversion() {
        let flags = Flags {
            zero: true,
            subtract: false,
            half_carry: true,
            carry: false,
        };
        assert_eq!(flags.to_u8(), 0b1010_0000);

        let flags2 = Flags::from_u8(0b1010_0000);
        assert_eq!(flags2.zero, true);
        assert_eq!(flags2.subtract, false);
        assert_eq!(flags2.half_carry, true);
        assert_eq!(flags2.carry, false);
    }

    #[test]
    fn test_register_pairs() {
        let mut regs = Registers::new();

        regs.set_bc(0x1234);
        assert_eq!(regs.b, 0x12);
        assert_eq!(regs.c, 0x34);
        assert_eq!(regs.bc(), 0x1234);

        regs.set_hl(0xABCD);
        assert_eq!(regs.h, 0xAB);
        assert_eq!(regs.l, 0xCD);
        assert_eq!(regs.hl(), 0xABCD);
    }
}
