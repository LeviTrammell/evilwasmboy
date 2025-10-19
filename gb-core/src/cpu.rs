use crate::mmu::Mmu;
use crate::registers::Registers;

/// GameBoy CPU (Sharp LR35902)
///
/// This is a Z80-derived CPU with some differences:
/// - No shadow registers
/// - Different instruction set
/// - 4.194304 MHz clock speed
#[derive(Debug)]
pub struct Cpu {
    pub regs: Registers,
    pub mmu: Mmu,
    pub halted: bool,
    pub ime: bool, // Interrupt Master Enable
    pub ei_delay: u8, // EI has 1 instruction delay (0 = no delay, 1 = enable after next instr, 2 = enable after this instr)
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            regs: Registers::new(),
            mmu: Mmu::new(),
            halted: false,
            ime: false,
            ei_delay: 0,
        }
    }

    /// Reset CPU to initial state
    pub fn reset(&mut self) {
        self.regs = Registers::new();
        self.halted = false;
        self.ime = false;
        self.ei_delay = 0;
    }

    /// Execute one instruction and return cycle count
    pub fn step(&mut self) -> u32 {
        // Handle interrupts
        let interrupt_cycles = self.handle_interrupts();
        if interrupt_cycles > 0 {
            return interrupt_cycles;
        }

        if self.halted {
            // When halted, CPU does nothing but still consumes cycles
            // Interrupts can wake from halt
            // Still need to update timer and PPU even when halted
            self.mmu.update_timer(4);
            self.mmu.update_ppu(4);
            return 4;
        }

        let opcode = self.fetch_byte();
        let cycles = self.execute(opcode);

        // Update timer and PPU
        self.mmu.update_timer(cycles);
        self.mmu.update_ppu(cycles);

        // Handle EI delay (IME is enabled after next instruction)
        if self.ei_delay > 0 {
            self.ei_delay -= 1;
            if self.ei_delay == 0 {
                self.ime = true;
            }
        }

        cycles
    }

    /// Handle interrupts - returns cycle count if an interrupt was processed
    fn handle_interrupts(&mut self) -> u32 {
        let if_reg = self.mmu.read_byte(0xFF0F);
        let ie_reg = self.mmu.read_byte(0xFFFF);
        let interrupts = if_reg & ie_reg & 0x1F;

        // Wake from HALT if any enabled interrupt is pending (even if IME=0)
        if self.halted && interrupts != 0 {
            self.halted = false;
        }

        // Only service interrupts if IME is enabled
        if !self.ime {
            return 0;
        }

        if interrupts == 0 {
            return 0;
        }

        // Find the highest priority interrupt (lowest bit)
        for i in 0..5 {
            if (interrupts & (1 << i)) != 0 {
                // Clear IME
                self.ime = false;

                // Clear the interrupt flag
                self.mmu.write_byte(0xFF0F, if_reg & !(1 << i));

                // Push PC onto stack
                self.push(self.regs.pc);

                // Jump to interrupt vector
                let vector = match i {
                    0 => 0x0040, // V-Blank
                    1 => 0x0048, // LCD STAT
                    2 => 0x0050, // Timer
                    3 => 0x0058, // Serial
                    4 => 0x0060, // Joypad
                    _ => unreachable!(),
                };
                self.regs.pc = vector;

                // Wake from HALT
                self.halted = false;

                // Interrupt handling takes 20 cycles (5 M-cycles)
                return 20;
            }
        }

        0
    }

    /// Fetch a byte from PC and increment PC
    #[inline]
    fn fetch_byte(&mut self) -> u8 {
        let byte = self.mmu.read_byte(self.regs.pc);
        self.regs.pc = self.regs.pc.wrapping_add(1);
        byte
    }

    /// Fetch a word (16-bit) from PC and increment PC by 2
    #[inline]
    fn fetch_word(&mut self) -> u16 {
        let word = self.mmu.read_word(self.regs.pc);
        self.regs.pc = self.regs.pc.wrapping_add(2);
        word
    }

    /// Push a word onto the stack
    #[inline]
    fn push(&mut self, value: u16) {
        self.regs.sp = self.regs.sp.wrapping_sub(2);
        self.mmu.write_word(self.regs.sp, value);
    }

    /// Pop a word from the stack
    #[inline]
    fn pop(&mut self) -> u16 {
        let value = self.mmu.read_word(self.regs.sp);
        self.regs.sp = self.regs.sp.wrapping_add(2);
        value
    }

    /// Add two 8-bit values and set flags
    #[inline]
    fn add_u8(&mut self, a: u8, b: u8) -> u8 {
        let result = a.wrapping_add(b);
        self.regs.f.zero = result == 0;
        self.regs.f.subtract = false;
        self.regs.f.half_carry = (a & 0x0F) + (b & 0x0F) > 0x0F;
        self.regs.f.carry = (a as u16) + (b as u16) > 0xFF;
        result
    }

    /// Add two 8-bit values with carry and set flags
    #[inline]
    fn adc_u8(&mut self, a: u8, b: u8) -> u8 {
        let carry = if self.regs.f.carry { 1 } else { 0 };
        let result = a.wrapping_add(b).wrapping_add(carry);
        self.regs.f.zero = result == 0;
        self.regs.f.subtract = false;
        self.regs.f.half_carry = (a & 0x0F) + (b & 0x0F) + carry > 0x0F;
        self.regs.f.carry = (a as u16) + (b as u16) + (carry as u16) > 0xFF;
        result
    }

    /// Subtract two 8-bit values and set flags
    #[inline]
    fn sub_u8(&mut self, a: u8, b: u8) -> u8 {
        let result = a.wrapping_sub(b);
        self.regs.f.zero = result == 0;
        self.regs.f.subtract = true;
        self.regs.f.half_carry = (a & 0x0F) < (b & 0x0F);
        self.regs.f.carry = a < b;
        result
    }

    /// Subtract two 8-bit values with carry and set flags
    #[inline]
    fn sbc_u8(&mut self, a: u8, b: u8) -> u8 {
        let carry = if self.regs.f.carry { 1 } else { 0 };
        let result = a.wrapping_sub(b).wrapping_sub(carry);
        self.regs.f.zero = result == 0;
        self.regs.f.subtract = true;
        self.regs.f.half_carry = (a & 0x0F) < (b & 0x0F) + carry;
        self.regs.f.carry = (a as u16) < (b as u16) + (carry as u16);
        result
    }

    /// AND two 8-bit values and set flags
    #[inline]
    fn and_u8(&mut self, a: u8, b: u8) -> u8 {
        let result = a & b;
        self.regs.f.zero = result == 0;
        self.regs.f.subtract = false;
        self.regs.f.half_carry = true;
        self.regs.f.carry = false;
        result
    }

    /// XOR two 8-bit values and set flags
    #[inline]
    fn xor_u8(&mut self, a: u8, b: u8) -> u8 {
        let result = a ^ b;
        self.regs.f.zero = result == 0;
        self.regs.f.subtract = false;
        self.regs.f.half_carry = false;
        self.regs.f.carry = false;
        result
    }

    /// OR two 8-bit values and set flags
    #[inline]
    fn or_u8(&mut self, a: u8, b: u8) -> u8 {
        let result = a | b;
        self.regs.f.zero = result == 0;
        self.regs.f.subtract = false;
        self.regs.f.half_carry = false;
        self.regs.f.carry = false;
        result
    }

    /// Compare two 8-bit values and set flags (same as SUB but don't store result)
    #[inline]
    fn cp_u8(&mut self, a: u8, b: u8) {
        self.regs.f.zero = a == b;
        self.regs.f.subtract = true;
        self.regs.f.half_carry = (a & 0x0F) < (b & 0x0F);
        self.regs.f.carry = a < b;
    }

    /// Increment an 8-bit value and set flags (doesn't affect carry)
    #[inline]
    fn inc_u8(&mut self, value: u8) -> u8 {
        let result = value.wrapping_add(1);
        self.regs.f.zero = result == 0;
        self.regs.f.subtract = false;
        self.regs.f.half_carry = (value & 0x0F) == 0x0F;
        result
    }

    /// Decrement an 8-bit value and set flags (doesn't affect carry)
    #[inline]
    fn dec_u8(&mut self, value: u8) -> u8 {
        let result = value.wrapping_sub(1);
        self.regs.f.zero = result == 0;
        self.regs.f.subtract = true;
        self.regs.f.half_carry = (value & 0x0F) == 0x00;
        result
    }

    /// Add two 16-bit values and set flags
    #[inline]
    fn add_u16(&mut self, a: u16, b: u16) -> u16 {
        let result = a.wrapping_add(b);
        self.regs.f.subtract = false;
        self.regs.f.half_carry = (a & 0x0FFF) + (b & 0x0FFF) > 0x0FFF;
        self.regs.f.carry = (a as u32) + (b as u32) > 0xFFFF;
        result
    }

    /// Add signed 8-bit to 16-bit (for ADD SP,e)
    #[inline]
    fn add_sp_e(&mut self, sp: u16, e: i8) -> u16 {
        let result = sp.wrapping_add(e as u16);
        self.regs.f.zero = false;
        self.regs.f.subtract = false;
        // For ADD SP,e, flags are set based on lower byte only
        let e_u8 = e as u8;
        self.regs.f.half_carry = ((sp & 0x0F) + (e_u8 as u16 & 0x0F)) > 0x0F;
        self.regs.f.carry = ((sp & 0xFF) + (e_u8 as u16)) > 0xFF;
        result
    }

    /// Execute an opcode and return cycle count
    fn execute(&mut self, opcode: u8) -> u32 {
        match opcode {
            // NOP - No operation
            0x00 => 4,

            // LD BC, nn
            0x01 => {
                let nn = self.fetch_word();
                self.regs.set_bc(nn);
                12
            }

            // LD (BC), A
            0x02 => {
                let addr = self.regs.bc();
                self.mmu.write_byte(addr, self.regs.a);
                8
            }

            // INC BC
            0x03 => {
                let bc = self.regs.bc().wrapping_add(1);
                self.regs.set_bc(bc);
                8
            }

            // INC B
            0x04 => {
                self.regs.b = self.inc_u8(self.regs.b);
                4
            }

            // DEC B
            0x05 => {
                self.regs.b = self.dec_u8(self.regs.b);
                4
            }

            // LD B, n
            0x06 => {
                self.regs.b = self.fetch_byte();
                8
            }

            // RLCA - Rotate A left
            0x07 => {
                let carry = (self.regs.a & 0x80) >> 7;
                self.regs.a = (self.regs.a << 1) | carry;
                self.regs.f.zero = false;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = carry != 0;
                4
            }

            // LD (nn), SP
            0x08 => {
                let addr = self.fetch_word();
                self.mmu.write_word(addr, self.regs.sp);
                20
            }

            // ADD HL, BC
            0x09 => {
                let hl = self.regs.hl();
                let bc = self.regs.bc();
                let result = self.add_u16(hl, bc);
                self.regs.set_hl(result);
                8
            }

            // LD A, (BC)
            0x0A => {
                let addr = self.regs.bc();
                self.regs.a = self.mmu.read_byte(addr);
                8
            }

            // DEC BC
            0x0B => {
                let bc = self.regs.bc().wrapping_sub(1);
                self.regs.set_bc(bc);
                8
            }

            // INC C
            0x0C => {
                self.regs.c = self.inc_u8(self.regs.c);
                4
            }

            // DEC C
            0x0D => {
                self.regs.c = self.dec_u8(self.regs.c);
                4
            }

            // LD C, n
            0x0E => {
                self.regs.c = self.fetch_byte();
                8
            }

            // RRCA - Rotate A right
            0x0F => {
                let carry = self.regs.a & 0x01;
                self.regs.a = (self.regs.a >> 1) | (carry << 7);
                self.regs.f.zero = false;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = carry != 0;
                4
            }

            // STOP
            0x10 => {
                // STOP is a 2-byte instruction
                self.fetch_byte();
                // TODO: Implement proper STOP behavior (halt CPU and LCD)
                self.halted = true;
                4
            }

            // LD DE, nn
            0x11 => {
                let nn = self.fetch_word();
                self.regs.set_de(nn);
                12
            }

            // LD (DE), A
            0x12 => {
                let addr = self.regs.de();
                self.mmu.write_byte(addr, self.regs.a);
                8
            }

            // INC DE
            0x13 => {
                let de = self.regs.de().wrapping_add(1);
                self.regs.set_de(de);
                8
            }

            // INC D
            0x14 => {
                self.regs.d = self.inc_u8(self.regs.d);
                4
            }

            // DEC D
            0x15 => {
                self.regs.d = self.dec_u8(self.regs.d);
                4
            }

            // LD D, n
            0x16 => {
                self.regs.d = self.fetch_byte();
                8
            }

            // RLA - Rotate A left through carry
            0x17 => {
                let carry = if self.regs.f.carry { 1 } else { 0 };
                let new_carry = (self.regs.a & 0x80) >> 7;
                self.regs.a = (self.regs.a << 1) | carry;
                self.regs.f.zero = false;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = new_carry != 0;
                4
            }

            // JR e - Relative jump
            0x18 => {
                let offset = self.fetch_byte() as i8;
                self.regs.pc = self.regs.pc.wrapping_add(offset as u16);
                12
            }

            // ADD HL, DE
            0x19 => {
                let hl = self.regs.hl();
                let de = self.regs.de();
                let result = self.add_u16(hl, de);
                self.regs.set_hl(result);
                8
            }

            // LD A, (DE)
            0x1A => {
                let addr = self.regs.de();
                self.regs.a = self.mmu.read_byte(addr);
                8
            }

            // DEC DE
            0x1B => {
                let de = self.regs.de().wrapping_sub(1);
                self.regs.set_de(de);
                8
            }

            // INC E
            0x1C => {
                self.regs.e = self.inc_u8(self.regs.e);
                4
            }

            // DEC E
            0x1D => {
                self.regs.e = self.dec_u8(self.regs.e);
                4
            }

            // LD E, n
            0x1E => {
                self.regs.e = self.fetch_byte();
                8
            }

            // RRA - Rotate A right through carry
            0x1F => {
                let carry = if self.regs.f.carry { 1 } else { 0 };
                let new_carry = self.regs.a & 0x01;
                self.regs.a = (self.regs.a >> 1) | (carry << 7);
                self.regs.f.zero = false;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = new_carry != 0;
                4
            }

            // JR NZ, e
            0x20 => {
                let offset = self.fetch_byte() as i8;
                if !self.regs.f.zero {
                    self.regs.pc = self.regs.pc.wrapping_add(offset as u16);
                    12
                } else {
                    8
                }
            }

            // LD HL, nn
            0x21 => {
                let nn = self.fetch_word();
                self.regs.set_hl(nn);
                12
            }

            // LD (HL+), A
            0x22 => {
                let addr = self.regs.hl();
                self.mmu.write_byte(addr, self.regs.a);
                self.regs.set_hl(addr.wrapping_add(1));
                8
            }

            // INC HL
            0x23 => {
                let hl = self.regs.hl().wrapping_add(1);
                self.regs.set_hl(hl);
                8
            }

            // INC H
            0x24 => {
                self.regs.h = self.inc_u8(self.regs.h);
                4
            }

            // DEC H
            0x25 => {
                self.regs.h = self.dec_u8(self.regs.h);
                4
            }

            // LD H, n
            0x26 => {
                self.regs.h = self.fetch_byte();
                8
            }

            // DAA - Decimal Adjust Accumulator
            0x27 => {
                let mut a = self.regs.a;
                if !self.regs.f.subtract {
                    if self.regs.f.carry || a > 0x99 {
                        a = a.wrapping_add(0x60);
                        self.regs.f.carry = true;
                    }
                    if self.regs.f.half_carry || (a & 0x0F) > 0x09 {
                        a = a.wrapping_add(0x06);
                    }
                } else {
                    if self.regs.f.carry {
                        a = a.wrapping_sub(0x60);
                    }
                    if self.regs.f.half_carry {
                        a = a.wrapping_sub(0x06);
                    }
                }
                self.regs.a = a;
                self.regs.f.zero = a == 0;
                self.regs.f.half_carry = false;
                4
            }

            // JR Z, e
            0x28 => {
                let offset = self.fetch_byte() as i8;
                if self.regs.f.zero {
                    self.regs.pc = self.regs.pc.wrapping_add(offset as u16);
                    12
                } else {
                    8
                }
            }

            // ADD HL, HL
            0x29 => {
                let hl = self.regs.hl();
                let result = self.add_u16(hl, hl);
                self.regs.set_hl(result);
                8
            }

            // LD A, (HL+)
            0x2A => {
                let addr = self.regs.hl();
                self.regs.a = self.mmu.read_byte(addr);
                self.regs.set_hl(addr.wrapping_add(1));
                8
            }

            // DEC HL
            0x2B => {
                let hl = self.regs.hl().wrapping_sub(1);
                self.regs.set_hl(hl);
                8
            }

            // INC L
            0x2C => {
                self.regs.l = self.inc_u8(self.regs.l);
                4
            }

            // DEC L
            0x2D => {
                self.regs.l = self.dec_u8(self.regs.l);
                4
            }

            // LD L, n
            0x2E => {
                self.regs.l = self.fetch_byte();
                8
            }

            // CPL - Complement A
            0x2F => {
                self.regs.a = !self.regs.a;
                self.regs.f.subtract = true;
                self.regs.f.half_carry = true;
                4
            }

            // JR NC, e
            0x30 => {
                let offset = self.fetch_byte() as i8;
                if !self.regs.f.carry {
                    self.regs.pc = self.regs.pc.wrapping_add(offset as u16);
                    12
                } else {
                    8
                }
            }

            // LD SP, nn
            0x31 => {
                self.regs.sp = self.fetch_word();
                12
            }

            // LD (HL-), A
            0x32 => {
                let addr = self.regs.hl();
                self.mmu.write_byte(addr, self.regs.a);
                self.regs.set_hl(addr.wrapping_sub(1));
                8
            }

            // INC SP
            0x33 => {
                self.regs.sp = self.regs.sp.wrapping_add(1);
                8
            }

            // INC (HL)
            0x34 => {
                let addr = self.regs.hl();
                let value = self.mmu.read_byte(addr);
                let result = self.inc_u8(value);
                self.mmu.write_byte(addr, result);
                12
            }

            // DEC (HL)
            0x35 => {
                let addr = self.regs.hl();
                let value = self.mmu.read_byte(addr);
                let result = self.dec_u8(value);
                self.mmu.write_byte(addr, result);
                12
            }

            // LD (HL), n
            0x36 => {
                let n = self.fetch_byte();
                let addr = self.regs.hl();
                self.mmu.write_byte(addr, n);
                12
            }

            // SCF - Set Carry Flag
            0x37 => {
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = true;
                4
            }

            // JR C, e
            0x38 => {
                let offset = self.fetch_byte() as i8;
                if self.regs.f.carry {
                    self.regs.pc = self.regs.pc.wrapping_add(offset as u16);
                    12
                } else {
                    8
                }
            }

            // ADD HL, SP
            0x39 => {
                let hl = self.regs.hl();
                let sp = self.regs.sp;
                let result = self.add_u16(hl, sp);
                self.regs.set_hl(result);
                8
            }

            // LD A, (HL-)
            0x3A => {
                let addr = self.regs.hl();
                self.regs.a = self.mmu.read_byte(addr);
                self.regs.set_hl(addr.wrapping_sub(1));
                8
            }

            // DEC SP
            0x3B => {
                self.regs.sp = self.regs.sp.wrapping_sub(1);
                8
            }

            // INC A
            0x3C => {
                self.regs.a = self.inc_u8(self.regs.a);
                4
            }

            // DEC A
            0x3D => {
                self.regs.a = self.dec_u8(self.regs.a);
                4
            }

            // LD A, n
            0x3E => {
                self.regs.a = self.fetch_byte();
                8
            }

            // CCF - Complement Carry Flag
            0x3F => {
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = !self.regs.f.carry;
                4
            }

            // LD B, B through LD A, A (0x40-0x7F except 0x76 which is HALT)
            // LD r, r' instructions
            #[allow(clippy::self_assignment)]
            0x40 => { self.regs.b = self.regs.b; 4 }
            0x41 => { self.regs.b = self.regs.c; 4 }
            0x42 => { self.regs.b = self.regs.d; 4 }
            0x43 => { self.regs.b = self.regs.e; 4 }
            0x44 => { self.regs.b = self.regs.h; 4 }
            0x45 => { self.regs.b = self.regs.l; 4 }
            0x46 => { self.regs.b = self.mmu.read_byte(self.regs.hl()); 8 }
            0x47 => { self.regs.b = self.regs.a; 4 }

            0x48 => { self.regs.c = self.regs.b; 4 }
            #[allow(clippy::self_assignment)]
            0x49 => { self.regs.c = self.regs.c; 4 }
            0x4A => { self.regs.c = self.regs.d; 4 }
            0x4B => { self.regs.c = self.regs.e; 4 }
            0x4C => { self.regs.c = self.regs.h; 4 }
            0x4D => { self.regs.c = self.regs.l; 4 }
            0x4E => { self.regs.c = self.mmu.read_byte(self.regs.hl()); 8 }
            0x4F => { self.regs.c = self.regs.a; 4 }

            0x50 => { self.regs.d = self.regs.b; 4 }
            0x51 => { self.regs.d = self.regs.c; 4 }
            #[allow(clippy::self_assignment)]
            0x52 => { self.regs.d = self.regs.d; 4 }
            0x53 => { self.regs.d = self.regs.e; 4 }
            0x54 => { self.regs.d = self.regs.h; 4 }
            0x55 => { self.regs.d = self.regs.l; 4 }
            0x56 => { self.regs.d = self.mmu.read_byte(self.regs.hl()); 8 }
            0x57 => { self.regs.d = self.regs.a; 4 }

            0x58 => { self.regs.e = self.regs.b; 4 }
            0x59 => { self.regs.e = self.regs.c; 4 }
            0x5A => { self.regs.e = self.regs.d; 4 }
            #[allow(clippy::self_assignment)]
            0x5B => { self.regs.e = self.regs.e; 4 }
            0x5C => { self.regs.e = self.regs.h; 4 }
            0x5D => { self.regs.e = self.regs.l; 4 }
            0x5E => { self.regs.e = self.mmu.read_byte(self.regs.hl()); 8 }
            0x5F => { self.regs.e = self.regs.a; 4 }

            0x60 => { self.regs.h = self.regs.b; 4 }
            0x61 => { self.regs.h = self.regs.c; 4 }
            0x62 => { self.regs.h = self.regs.d; 4 }
            0x63 => { self.regs.h = self.regs.e; 4 }
            #[allow(clippy::self_assignment)]
            0x64 => { self.regs.h = self.regs.h; 4 }
            0x65 => { self.regs.h = self.regs.l; 4 }
            0x66 => { self.regs.h = self.mmu.read_byte(self.regs.hl()); 8 }
            0x67 => { self.regs.h = self.regs.a; 4 }

            0x68 => { self.regs.l = self.regs.b; 4 }
            0x69 => { self.regs.l = self.regs.c; 4 }
            0x6A => { self.regs.l = self.regs.d; 4 }
            0x6B => { self.regs.l = self.regs.e; 4 }
            0x6C => { self.regs.l = self.regs.h; 4 }
            #[allow(clippy::self_assignment)]
            0x6D => { self.regs.l = self.regs.l; 4 }
            0x6E => { self.regs.l = self.mmu.read_byte(self.regs.hl()); 8 }
            0x6F => { self.regs.l = self.regs.a; 4 }

            0x70 => { self.mmu.write_byte(self.regs.hl(), self.regs.b); 8 }
            0x71 => { self.mmu.write_byte(self.regs.hl(), self.regs.c); 8 }
            0x72 => { self.mmu.write_byte(self.regs.hl(), self.regs.d); 8 }
            0x73 => { self.mmu.write_byte(self.regs.hl(), self.regs.e); 8 }
            0x74 => { self.mmu.write_byte(self.regs.hl(), self.regs.h); 8 }
            0x75 => { self.mmu.write_byte(self.regs.hl(), self.regs.l); 8 }

            // HALT
            0x76 => {
                self.halted = true;
                4
            }

            0x77 => { self.mmu.write_byte(self.regs.hl(), self.regs.a); 8 }

            0x78 => { self.regs.a = self.regs.b; 4 }
            0x79 => { self.regs.a = self.regs.c; 4 }
            0x7A => { self.regs.a = self.regs.d; 4 }
            0x7B => { self.regs.a = self.regs.e; 4 }
            0x7C => { self.regs.a = self.regs.h; 4 }
            0x7D => { self.regs.a = self.regs.l; 4 }
            0x7E => { self.regs.a = self.mmu.read_byte(self.regs.hl()); 8 }
            #[allow(clippy::self_assignment)]
            0x7F => { self.regs.a = self.regs.a; 4 }

            // ADD A, r
            0x80 => { self.regs.a = self.add_u8(self.regs.a, self.regs.b); 4 }
            0x81 => { self.regs.a = self.add_u8(self.regs.a, self.regs.c); 4 }
            0x82 => { self.regs.a = self.add_u8(self.regs.a, self.regs.d); 4 }
            0x83 => { self.regs.a = self.add_u8(self.regs.a, self.regs.e); 4 }
            0x84 => { self.regs.a = self.add_u8(self.regs.a, self.regs.h); 4 }
            0x85 => { self.regs.a = self.add_u8(self.regs.a, self.regs.l); 4 }
            0x86 => {
                let value = self.mmu.read_byte(self.regs.hl());
                self.regs.a = self.add_u8(self.regs.a, value);
                8
            }
            0x87 => { self.regs.a = self.add_u8(self.regs.a, self.regs.a); 4 }

            // ADC A, r
            0x88 => { self.regs.a = self.adc_u8(self.regs.a, self.regs.b); 4 }
            0x89 => { self.regs.a = self.adc_u8(self.regs.a, self.regs.c); 4 }
            0x8A => { self.regs.a = self.adc_u8(self.regs.a, self.regs.d); 4 }
            0x8B => { self.regs.a = self.adc_u8(self.regs.a, self.regs.e); 4 }
            0x8C => { self.regs.a = self.adc_u8(self.regs.a, self.regs.h); 4 }
            0x8D => { self.regs.a = self.adc_u8(self.regs.a, self.regs.l); 4 }
            0x8E => {
                let value = self.mmu.read_byte(self.regs.hl());
                self.regs.a = self.adc_u8(self.regs.a, value);
                8
            }
            0x8F => { self.regs.a = self.adc_u8(self.regs.a, self.regs.a); 4 }

            // SUB r
            0x90 => { self.regs.a = self.sub_u8(self.regs.a, self.regs.b); 4 }
            0x91 => { self.regs.a = self.sub_u8(self.regs.a, self.regs.c); 4 }
            0x92 => { self.regs.a = self.sub_u8(self.regs.a, self.regs.d); 4 }
            0x93 => { self.regs.a = self.sub_u8(self.regs.a, self.regs.e); 4 }
            0x94 => { self.regs.a = self.sub_u8(self.regs.a, self.regs.h); 4 }
            0x95 => { self.regs.a = self.sub_u8(self.regs.a, self.regs.l); 4 }
            0x96 => {
                let value = self.mmu.read_byte(self.regs.hl());
                self.regs.a = self.sub_u8(self.regs.a, value);
                8
            }
            0x97 => { self.regs.a = self.sub_u8(self.regs.a, self.regs.a); 4 }

            // SBC A, r
            0x98 => { self.regs.a = self.sbc_u8(self.regs.a, self.regs.b); 4 }
            0x99 => { self.regs.a = self.sbc_u8(self.regs.a, self.regs.c); 4 }
            0x9A => { self.regs.a = self.sbc_u8(self.regs.a, self.regs.d); 4 }
            0x9B => { self.regs.a = self.sbc_u8(self.regs.a, self.regs.e); 4 }
            0x9C => { self.regs.a = self.sbc_u8(self.regs.a, self.regs.h); 4 }
            0x9D => { self.regs.a = self.sbc_u8(self.regs.a, self.regs.l); 4 }
            0x9E => {
                let value = self.mmu.read_byte(self.regs.hl());
                self.regs.a = self.sbc_u8(self.regs.a, value);
                8
            }
            0x9F => { self.regs.a = self.sbc_u8(self.regs.a, self.regs.a); 4 }

            // AND r
            0xA0 => { self.regs.a = self.and_u8(self.regs.a, self.regs.b); 4 }
            0xA1 => { self.regs.a = self.and_u8(self.regs.a, self.regs.c); 4 }
            0xA2 => { self.regs.a = self.and_u8(self.regs.a, self.regs.d); 4 }
            0xA3 => { self.regs.a = self.and_u8(self.regs.a, self.regs.e); 4 }
            0xA4 => { self.regs.a = self.and_u8(self.regs.a, self.regs.h); 4 }
            0xA5 => { self.regs.a = self.and_u8(self.regs.a, self.regs.l); 4 }
            0xA6 => {
                let value = self.mmu.read_byte(self.regs.hl());
                self.regs.a = self.and_u8(self.regs.a, value);
                8
            }
            0xA7 => { self.regs.a = self.and_u8(self.regs.a, self.regs.a); 4 }

            // XOR r
            0xA8 => { self.regs.a = self.xor_u8(self.regs.a, self.regs.b); 4 }
            0xA9 => { self.regs.a = self.xor_u8(self.regs.a, self.regs.c); 4 }
            0xAA => { self.regs.a = self.xor_u8(self.regs.a, self.regs.d); 4 }
            0xAB => { self.regs.a = self.xor_u8(self.regs.a, self.regs.e); 4 }
            0xAC => { self.regs.a = self.xor_u8(self.regs.a, self.regs.h); 4 }
            0xAD => { self.regs.a = self.xor_u8(self.regs.a, self.regs.l); 4 }
            0xAE => {
                let value = self.mmu.read_byte(self.regs.hl());
                self.regs.a = self.xor_u8(self.regs.a, value);
                8
            }
            0xAF => { self.regs.a = self.xor_u8(self.regs.a, self.regs.a); 4 }

            // OR r
            0xB0 => { self.regs.a = self.or_u8(self.regs.a, self.regs.b); 4 }
            0xB1 => { self.regs.a = self.or_u8(self.regs.a, self.regs.c); 4 }
            0xB2 => { self.regs.a = self.or_u8(self.regs.a, self.regs.d); 4 }
            0xB3 => { self.regs.a = self.or_u8(self.regs.a, self.regs.e); 4 }
            0xB4 => { self.regs.a = self.or_u8(self.regs.a, self.regs.h); 4 }
            0xB5 => { self.regs.a = self.or_u8(self.regs.a, self.regs.l); 4 }
            0xB6 => {
                let value = self.mmu.read_byte(self.regs.hl());
                self.regs.a = self.or_u8(self.regs.a, value);
                8
            }
            0xB7 => { self.regs.a = self.or_u8(self.regs.a, self.regs.a); 4 }

            // CP r
            0xB8 => { self.cp_u8(self.regs.a, self.regs.b); 4 }
            0xB9 => { self.cp_u8(self.regs.a, self.regs.c); 4 }
            0xBA => { self.cp_u8(self.regs.a, self.regs.d); 4 }
            0xBB => { self.cp_u8(self.regs.a, self.regs.e); 4 }
            0xBC => { self.cp_u8(self.regs.a, self.regs.h); 4 }
            0xBD => { self.cp_u8(self.regs.a, self.regs.l); 4 }
            0xBE => {
                let value = self.mmu.read_byte(self.regs.hl());
                self.cp_u8(self.regs.a, value);
                8
            }
            0xBF => { self.cp_u8(self.regs.a, self.regs.a); 4 }

            // RET NZ
            0xC0 => {
                if !self.regs.f.zero {
                    self.regs.pc = self.pop();
                    20
                } else {
                    8
                }
            }

            // POP BC
            0xC1 => {
                let value = self.pop();
                self.regs.set_bc(value);
                12
            }

            // JP NZ, nn
            0xC2 => {
                let addr = self.fetch_word();
                if !self.regs.f.zero {
                    self.regs.pc = addr;
                    16
                } else {
                    12
                }
            }

            // JP nn
            0xC3 => {
                let addr = self.fetch_word();
                self.regs.pc = addr;
                16
            }

            // CALL NZ, nn
            0xC4 => {
                let addr = self.fetch_word();
                if !self.regs.f.zero {
                    self.push(self.regs.pc);
                    self.regs.pc = addr;
                    24
                } else {
                    12
                }
            }

            // PUSH BC
            0xC5 => {
                let bc = self.regs.bc();
                self.push(bc);
                16
            }

            // ADD A, n
            0xC6 => {
                let n = self.fetch_byte();
                self.regs.a = self.add_u8(self.regs.a, n);
                8
            }

            // RST 00H
            0xC7 => {
                self.push(self.regs.pc);
                self.regs.pc = 0x0000;
                16
            }

            // RET Z
            0xC8 => {
                if self.regs.f.zero {
                    self.regs.pc = self.pop();
                    20
                } else {
                    8
                }
            }

            // RET
            0xC9 => {
                self.regs.pc = self.pop();
                16
            }

            // JP Z, nn
            0xCA => {
                let addr = self.fetch_word();
                if self.regs.f.zero {
                    self.regs.pc = addr;
                    16
                } else {
                    12
                }
            }

            // CB prefix - Extended instructions
            0xCB => {
                let cb_opcode = self.fetch_byte();
                self.execute_cb(cb_opcode)
            }

            // CALL Z, nn
            0xCC => {
                let addr = self.fetch_word();
                if self.regs.f.zero {
                    self.push(self.regs.pc);
                    self.regs.pc = addr;
                    24
                } else {
                    12
                }
            }

            // CALL nn
            0xCD => {
                let addr = self.fetch_word();
                self.push(self.regs.pc);
                self.regs.pc = addr;
                24
            }

            // ADC A, n
            0xCE => {
                let n = self.fetch_byte();
                self.regs.a = self.adc_u8(self.regs.a, n);
                8
            }

            // RST 08H
            0xCF => {
                self.push(self.regs.pc);
                self.regs.pc = 0x0008;
                16
            }

            // RET NC
            0xD0 => {
                if !self.regs.f.carry {
                    self.regs.pc = self.pop();
                    20
                } else {
                    8
                }
            }

            // POP DE
            0xD1 => {
                let value = self.pop();
                self.regs.set_de(value);
                12
            }

            // JP NC, nn
            0xD2 => {
                let addr = self.fetch_word();
                if !self.regs.f.carry {
                    self.regs.pc = addr;
                    16
                } else {
                    12
                }
            }

            // 0xD3 - No opcode (illegal)
            0xD3 => {
                warn!("Illegal opcode: 0xD3");
                4
            }

            // CALL NC, nn
            0xD4 => {
                let addr = self.fetch_word();
                if !self.regs.f.carry {
                    self.push(self.regs.pc);
                    self.regs.pc = addr;
                    24
                } else {
                    12
                }
            }

            // PUSH DE
            0xD5 => {
                let de = self.regs.de();
                self.push(de);
                16
            }

            // SUB n
            0xD6 => {
                let n = self.fetch_byte();
                self.regs.a = self.sub_u8(self.regs.a, n);
                8
            }

            // RST 10H
            0xD7 => {
                self.push(self.regs.pc);
                self.regs.pc = 0x0010;
                16
            }

            // RET C
            0xD8 => {
                if self.regs.f.carry {
                    self.regs.pc = self.pop();
                    20
                } else {
                    8
                }
            }

            // RETI - Return and enable interrupts
            0xD9 => {
                self.regs.pc = self.pop();
                self.ime = true;
                16
            }

            // JP C, nn
            0xDA => {
                let addr = self.fetch_word();
                if self.regs.f.carry {
                    self.regs.pc = addr;
                    16
                } else {
                    12
                }
            }

            // 0xDB - No opcode (illegal)
            0xDB => {
                warn!("Illegal opcode: 0xDB");
                4
            }

            // CALL C, nn
            0xDC => {
                let addr = self.fetch_word();
                if self.regs.f.carry {
                    self.push(self.regs.pc);
                    self.regs.pc = addr;
                    24
                } else {
                    12
                }
            }

            // 0xDD - No opcode (illegal)
            0xDD => {
                warn!("Illegal opcode: 0xDD");
                4
            }

            // SBC A, n
            0xDE => {
                let n = self.fetch_byte();
                self.regs.a = self.sbc_u8(self.regs.a, n);
                8
            }

            // RST 18H
            0xDF => {
                self.push(self.regs.pc);
                self.regs.pc = 0x0018;
                16
            }

            // LDH (n), A
            0xE0 => {
                let offset = self.fetch_byte() as u16;
                self.mmu.write_byte(0xFF00 + offset, self.regs.a);
                12
            }

            // POP HL
            0xE1 => {
                let value = self.pop();
                self.regs.set_hl(value);
                12
            }

            // LD (C), A
            0xE2 => {
                let addr = 0xFF00 + (self.regs.c as u16);
                self.mmu.write_byte(addr, self.regs.a);
                8
            }

            // 0xE3, 0xE4 - No opcodes (illegal)
            0xE3 | 0xE4 => {
                warn!("Illegal opcode: {:#04X}", opcode);
                4
            }

            // PUSH HL
            0xE5 => {
                let hl = self.regs.hl();
                self.push(hl);
                16
            }

            // AND n
            0xE6 => {
                let n = self.fetch_byte();
                self.regs.a = self.and_u8(self.regs.a, n);
                8
            }

            // RST 20H
            0xE7 => {
                self.push(self.regs.pc);
                self.regs.pc = 0x0020;
                16
            }

            // ADD SP, e
            0xE8 => {
                let e = self.fetch_byte() as i8;
                self.regs.sp = self.add_sp_e(self.regs.sp, e);
                16
            }

            // JP (HL)
            0xE9 => {
                self.regs.pc = self.regs.hl();
                4
            }

            // LD (nn), A
            0xEA => {
                let addr = self.fetch_word();
                self.mmu.write_byte(addr, self.regs.a);
                16
            }

            // 0xEB, 0xEC, 0xED - No opcodes (illegal)
            0xEB | 0xEC | 0xED => {
                warn!("Illegal opcode: {:#04X}", opcode);
                4
            }

            // XOR n
            0xEE => {
                let n = self.fetch_byte();
                self.regs.a = self.xor_u8(self.regs.a, n);
                8
            }

            // RST 28H
            0xEF => {
                self.push(self.regs.pc);
                self.regs.pc = 0x0028;
                16
            }

            // LDH A, (n)
            0xF0 => {
                let offset = self.fetch_byte() as u16;
                self.regs.a = self.mmu.read_byte(0xFF00 + offset);
                12
            }

            // POP AF
            0xF1 => {
                let value = self.pop();
                self.regs.set_af(value);
                12
            }

            // LD A, (C)
            0xF2 => {
                let addr = 0xFF00 + (self.regs.c as u16);
                self.regs.a = self.mmu.read_byte(addr);
                8
            }

            // DI - Disable interrupts
            0xF3 => {
                self.ime = false;
                4
            }

            // 0xF4 - No opcode (illegal)
            0xF4 => {
                warn!("Illegal opcode: 0xF4");
                4
            }

            // PUSH AF
            0xF5 => {
                let af = self.regs.af();
                self.push(af);
                16
            }

            // OR n
            0xF6 => {
                let n = self.fetch_byte();
                self.regs.a = self.or_u8(self.regs.a, n);
                8
            }

            // RST 30H
            0xF7 => {
                self.push(self.regs.pc);
                self.regs.pc = 0x0030;
                16
            }

            // LD HL, SP+e
            0xF8 => {
                let e = self.fetch_byte() as i8;
                let result = self.add_sp_e(self.regs.sp, e);
                self.regs.set_hl(result);
                12
            }

            // LD SP, HL
            0xF9 => {
                self.regs.sp = self.regs.hl();
                8
            }

            // LD A, (nn)
            0xFA => {
                let addr = self.fetch_word();
                self.regs.a = self.mmu.read_byte(addr);
                16
            }

            // EI - Enable interrupts
            0xFB => {
                // EI enables interrupts after the next instruction
                self.ei_delay = 2;
                4
            }

            // 0xFC, 0xFD - No opcodes (illegal)
            0xFC | 0xFD => {
                warn!("Illegal opcode: {:#04X}", opcode);
                4
            }

            // CP n
            0xFE => {
                let n = self.fetch_byte();
                self.cp_u8(self.regs.a, n);
                8
            }

            // RST 38H
            0xFF => {
                self.push(self.regs.pc);
                self.regs.pc = 0x0038;
                16
            }
        }
    }

    /// Execute CB-prefixed opcode
    fn execute_cb(&mut self, opcode: u8) -> u32 {
        match opcode {
            // RLC r - Rotate left
            0x00..=0x07 => {
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let carry = (value & 0x80) >> 7;
                let result = (value << 1) | carry;
                self.write_r8(reg_idx, result);
                self.regs.f.zero = result == 0;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = carry != 0;
                if reg_idx == 6 { 16 } else { 8 }
            }

            // RRC r - Rotate right
            0x08..=0x0F => {
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let carry = value & 0x01;
                let result = (value >> 1) | (carry << 7);
                self.write_r8(reg_idx, result);
                self.regs.f.zero = result == 0;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = carry != 0;
                if reg_idx == 6 { 16 } else { 8 }
            }

            // RL r - Rotate left through carry
            0x10..=0x17 => {
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let old_carry = if self.regs.f.carry { 1 } else { 0 };
                let new_carry = (value & 0x80) >> 7;
                let result = (value << 1) | old_carry;
                self.write_r8(reg_idx, result);
                self.regs.f.zero = result == 0;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = new_carry != 0;
                if reg_idx == 6 { 16 } else { 8 }
            }

            // RR r - Rotate right through carry
            0x18..=0x1F => {
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let old_carry = if self.regs.f.carry { 1 } else { 0 };
                let new_carry = value & 0x01;
                let result = (value >> 1) | (old_carry << 7);
                self.write_r8(reg_idx, result);
                self.regs.f.zero = result == 0;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = new_carry != 0;
                if reg_idx == 6 { 16 } else { 8 }
            }

            // SLA r - Shift left arithmetic
            0x20..=0x27 => {
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let carry = (value & 0x80) >> 7;
                let result = value << 1;
                self.write_r8(reg_idx, result);
                self.regs.f.zero = result == 0;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = carry != 0;
                if reg_idx == 6 { 16 } else { 8 }
            }

            // SRA r - Shift right arithmetic (keep MSB)
            0x28..=0x2F => {
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let carry = value & 0x01;
                let result = (value >> 1) | (value & 0x80);
                self.write_r8(reg_idx, result);
                self.regs.f.zero = result == 0;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = carry != 0;
                if reg_idx == 6 { 16 } else { 8 }
            }

            // SWAP r - Swap nibbles
            0x30..=0x37 => {
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let result = (value >> 4) | (value << 4);
                self.write_r8(reg_idx, result);
                self.regs.f.zero = result == 0;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = false;
                if reg_idx == 6 { 16 } else { 8 }
            }

            // SRL r - Shift right logical
            0x38..=0x3F => {
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let carry = value & 0x01;
                let result = value >> 1;
                self.write_r8(reg_idx, result);
                self.regs.f.zero = result == 0;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = false;
                self.regs.f.carry = carry != 0;
                if reg_idx == 6 { 16 } else { 8 }
            }

            // BIT b, r - Test bit
            0x40..=0x7F => {
                let bit = (opcode >> 3) & 0x07;
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let bit_set = (value & (1 << bit)) != 0;
                self.regs.f.zero = !bit_set;
                self.regs.f.subtract = false;
                self.regs.f.half_carry = true;
                if reg_idx == 6 { 12 } else { 8 }
            }

            // RES b, r - Reset bit
            0x80..=0xBF => {
                let bit = (opcode >> 3) & 0x07;
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let result = value & !(1 << bit);
                self.write_r8(reg_idx, result);
                if reg_idx == 6 { 16 } else { 8 }
            }

            // SET b, r - Set bit
            0xC0..=0xFF => {
                let bit = (opcode >> 3) & 0x07;
                let reg_idx = opcode & 0x07;
                let value = self.read_r8(reg_idx);
                let result = value | (1 << bit);
                self.write_r8(reg_idx, result);
                if reg_idx == 6 { 16 } else { 8 }
            }
        }
    }

    /// Read from 8-bit register by index (for CB instructions)
    /// 0=B, 1=C, 2=D, 3=E, 4=H, 5=L, 6=(HL), 7=A
    #[inline]
    fn read_r8(&self, idx: u8) -> u8 {
        match idx {
            0 => self.regs.b,
            1 => self.regs.c,
            2 => self.regs.d,
            3 => self.regs.e,
            4 => self.regs.h,
            5 => self.regs.l,
            6 => self.mmu.read_byte(self.regs.hl()),
            7 => self.regs.a,
            _ => unreachable!(),
        }
    }

    /// Write to 8-bit register by index (for CB instructions)
    #[inline]
    fn write_r8(&mut self, idx: u8, value: u8) {
        match idx {
            0 => self.regs.b = value,
            1 => self.regs.c = value,
            2 => self.regs.d = value,
            3 => self.regs.e = value,
            4 => self.regs.h = value,
            5 => self.regs.l = value,
            6 => self.mmu.write_byte(self.regs.hl(), value),
            7 => self.regs.a = value,
            _ => unreachable!(),
        }
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper function to create a minimal ROM with test code
    fn load_test_rom(cpu: &mut Cpu, code: &[u8]) {
        // Create minimal ROM header
        let mut rom = vec![0; 0x150];

        // Copy code starting at 0x0000
        let copy_len = code.len().min(rom.len());
        rom[..copy_len].copy_from_slice(&code[..copy_len]);

        // Set required header fields
        rom[0x0147] = 0x00; // ROM only (no MBC)
        rom[0x0148] = 0x00; // 32KB ROM
        rom[0x0149] = 0x00; // No RAM

        // Pad to 32KB
        rom.resize(0x8000, 0);

        // Load ROM
        cpu.mmu.load_rom(&rom).unwrap();
    }

    #[test]
    fn test_cpu_creation() {
        let cpu = Cpu::new();
        assert_eq!(cpu.regs.pc, 0x0000);
        assert_eq!(cpu.regs.sp, 0xFFFE);
        assert_eq!(cpu.halted, false);
    }

    #[test]
    fn test_nop_instruction() {
        let mut cpu = Cpu::new();
        load_test_rom(&mut cpu, &[0x00]); // NOP
        let cycles = cpu.step();
        assert_eq!(cycles, 4);
        assert_eq!(cpu.regs.pc, 0x0001);
    }

    #[test]
    fn test_ld_immediate() {
        let mut cpu = Cpu::new();
        load_test_rom(&mut cpu, &[0x3E, 0x42]); // LD A, n
        let cycles = cpu.step();
        assert_eq!(cycles, 8);
        assert_eq!(cpu.regs.a, 0x42);
        assert_eq!(cpu.regs.pc, 0x0002);
    }

    #[test]
    fn test_xor_a() {
        let mut cpu = Cpu::new();
        cpu.regs.a = 0xFF;
        load_test_rom(&mut cpu, &[0xAF]); // XOR A
        cpu.step();
        assert_eq!(cpu.regs.a, 0x00);
        assert_eq!(cpu.regs.f.zero, true);
    }

    #[test]
    fn test_halt() {
        let mut cpu = Cpu::new();
        load_test_rom(&mut cpu, &[0x76]); // HALT
        cpu.step();
        assert_eq!(cpu.halted, true);

        // After halted, CPU should still consume cycles
        let cycles = cpu.step();
        assert_eq!(cycles, 4);
    }

    #[test]
    fn test_jump() {
        let mut cpu = Cpu::new();
        load_test_rom(&mut cpu, &[0xC3, 0x34, 0x12]); // JP nn
        cpu.step();
        assert_eq!(cpu.regs.pc, 0x1234);
    }
}
