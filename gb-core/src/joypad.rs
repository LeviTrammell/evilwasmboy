/// GameBoy Joypad / Input handling
///
/// The joypad register (0xFF00) uses a matrix scanning system:
/// - Bit 5: Select button keys (0=select)
/// - Bit 4: Select direction keys (0=select)
/// - Bits 0-3: Input lines (0=pressed, 1=not pressed)
///
/// When bit 4 is clear (direction keys selected):
///   Bit 3: Down
///   Bit 2: Up
///   Bit 1: Left
///   Bit 0: Right
///
/// When bit 5 is clear (button keys selected):
///   Bit 3: Start
///   Bit 2: Select
///   Bit 1: B
///   Bit 0: A

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Right = 0,
    Left = 1,
    Up = 2,
    Down = 3,
    A = 4,
    B = 5,
    Select = 6,
    Start = 7,
}

/// Joypad state and register
#[derive(Debug, Clone)]
pub struct Joypad {
    /// Button states (true = pressed, false = released)
    buttons: [bool; 8],

    /// Selection register (bits 4-5 control which inputs are read)
    /// Bit 5: 0 = select button keys (A, B, Select, Start)
    /// Bit 4: 0 = select direction keys (Right, Left, Up, Down)
    select: u8,
}

impl Joypad {
    pub fn new() -> Self {
        Self {
            buttons: [false; 8],
            select: 0x00,
        }
    }

    /// Reset joypad state
    pub fn reset(&mut self) {
        self.buttons = [false; 8];
        self.select = 0x00;
    }

    /// Set button state
    pub fn set_button(&mut self, button: Button, pressed: bool) {
        self.buttons[button as usize] = pressed;
    }

    /// Get button state
    pub fn is_pressed(&self, button: Button) -> bool {
        self.buttons[button as usize]
    }

    /// Write to joypad register (0xFF00)
    /// Only bits 4-5 can be written (select lines)
    pub fn write(&mut self, value: u8) {
        self.select = value & 0x30; // Only bits 4-5 are writable
    }

    /// Read from joypad register (0xFF00)
    /// Returns current button state based on selection
    pub fn read(&self) -> u8 {
        let mut result = self.select | 0xC0; // Bits 6-7 are always 1

        // Check which input lines are selected
        let select_buttons = (self.select & 0x20) == 0; // Bit 5 clear = button keys
        let select_dpad = (self.select & 0x10) == 0;    // Bit 4 clear = direction keys

        // Initialize lower 4 bits to 1 (not pressed)
        result |= 0x0F;

        // Read button keys (A, B, Select, Start)
        if select_buttons {

            // Clear bits for pressed buttons (0 = pressed)
            if self.buttons[Button::Start as usize] {
                result &= !0x08; // Bit 3
            }
            if self.buttons[Button::Select as usize] {
                result &= !0x04; // Bit 2
            }
            if self.buttons[Button::B as usize] {
                result &= !0x02; // Bit 1
            }
            if self.buttons[Button::A as usize] {
                result &= !0x01; // Bit 0
            }
        }

        // Read direction keys (Right, Left, Up, Down)
        if select_dpad {
            // Clear bits for pressed buttons (0 = pressed)
            if self.buttons[Button::Down as usize] {
                result &= !0x08; // Bit 3
            }
            if self.buttons[Button::Up as usize] {
                result &= !0x04; // Bit 2
            }
            if self.buttons[Button::Left as usize] {
                result &= !0x02; // Bit 1
            }
            if self.buttons[Button::Right as usize] {
                result &= !0x01; // Bit 0
            }
        }

        result
    }
}

impl Default for Joypad {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_joypad_creation() {
        let joypad = Joypad::new();
        assert!(!joypad.is_pressed(Button::A));
        assert!(!joypad.is_pressed(Button::Start));
    }

    #[test]
    fn test_button_press() {
        let mut joypad = Joypad::new();

        // Press A button
        joypad.set_button(Button::A, true);
        assert!(joypad.is_pressed(Button::A));
        assert!(!joypad.is_pressed(Button::B));

        // Release A button
        joypad.set_button(Button::A, false);
        assert!(!joypad.is_pressed(Button::A));
    }

    #[test]
    fn test_joypad_register_button_keys() {
        let mut joypad = Joypad::new();

        // Select button keys (bit 5 = 0, bit 4 = 1)
        joypad.write(0x10);

        // No buttons pressed - all bits should be 1
        assert_eq!(joypad.read() & 0x0F, 0x0F);

        // Press A button
        joypad.set_button(Button::A, true);
        assert_eq!(joypad.read() & 0x0F, 0x0E); // Bit 0 clear

        // Press B button too
        joypad.set_button(Button::B, true);
        assert_eq!(joypad.read() & 0x0F, 0x0C); // Bits 0-1 clear

        // Press Start
        joypad.set_button(Button::Start, true);
        assert_eq!(joypad.read() & 0x0F, 0x04); // Bits 0, 1, 3 clear
    }

    #[test]
    fn test_joypad_register_direction_keys() {
        let mut joypad = Joypad::new();

        // Select direction keys (bit 4 = 0, bit 5 = 1)
        joypad.write(0x20);

        // No buttons pressed
        assert_eq!(joypad.read() & 0x0F, 0x0F);

        // Press Right
        joypad.set_button(Button::Right, true);
        assert_eq!(joypad.read() & 0x0F, 0x0E); // Bit 0 clear

        // Press Down too
        joypad.set_button(Button::Down, true);
        assert_eq!(joypad.read() & 0x0F, 0x06); // Bits 0, 3 clear
    }

    #[test]
    fn test_joypad_no_selection() {
        let mut joypad = Joypad::new();

        // No selection (both bits 4 and 5 set)
        joypad.write(0x30);

        // Press buttons
        joypad.set_button(Button::A, true);
        joypad.set_button(Button::Right, true);

        // Should return all 1s (no buttons detected)
        assert_eq!(joypad.read() & 0x0F, 0x0F);
    }

    #[test]
    fn test_joypad_reset() {
        let mut joypad = Joypad::new();

        joypad.set_button(Button::A, true);
        joypad.set_button(Button::Start, true);
        joypad.write(0x10);

        joypad.reset();

        assert!(!joypad.is_pressed(Button::A));
        assert!(!joypad.is_pressed(Button::Start));
        assert_eq!(joypad.read() & 0x0F, 0x0F);
    }
}
