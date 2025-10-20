//! WASM bindings for GameBoy emulator
//!
//! This module provides JavaScript-friendly bindings for the emulator
//! to run in a web browser.

use wasm_bindgen::prelude::*;
use crate::{GameBoy, joypad::Button};

/// WASM wrapper for GameBoy emulator
#[wasm_bindgen]
pub struct WasmGameBoy {
    gb: GameBoy,
}

#[wasm_bindgen]
impl WasmGameBoy {
    /// Create a new GameBoy instance
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        // Set panic hook for better error messages in browser console
        #[cfg(feature = "console_error_panic_hook")]
        console_error_panic_hook::set_once();

        Self {
            gb: GameBoy::new(),
        }
    }

    /// Load a ROM from bytes
    pub fn load_rom(&mut self, rom_data: &[u8]) -> Result<(), JsValue> {
        self.gb.load_rom(rom_data)
            .map_err(|e| JsValue::from_str(&format!("Failed to load ROM: {}", e)))
    }

    /// Execute one instruction and return cycle count
    pub fn step(&mut self) -> u32 {
        self.gb.step()
    }

    /// Execute for a specific number of cycles
    pub fn step_cycles(&mut self, cycles: u32) -> u32 {
        self.gb.step_cycles(cycles)
    }

    /// Execute one complete frame (~70224 cycles)
    /// This is the main entry point for the browser game loop
    pub fn step_frame(&mut self) {
        self.gb.step_cycles(70224);
    }

    /// Reset the emulator
    pub fn reset(&mut self) {
        self.gb.reset();
    }

    /// Get frame buffer as a JS-compatible array
    /// Returns RGB data (160×144×3 = 69,120 bytes)
    pub fn get_frame_buffer(&self) -> Vec<u8> {
        self.gb.frame_buffer().to_vec()
    }

    /// Get pointer to frame buffer (for zero-copy access)
    /// JavaScript can create a Uint8Array view directly on WASM memory
    pub fn frame_buffer_ptr(&self) -> *const u8 {
        self.gb.frame_buffer().as_ptr()
    }

    /// Get frame buffer size in bytes
    pub fn frame_buffer_size(&self) -> usize {
        160 * 144 * 3
    }

    /// Press a button
    /// button: 0=Right, 1=Left, 2=Up, 3=Down, 4=A, 5=B, 6=Select, 7=Start
    pub fn press_button(&mut self, button: u8) {
        if let Some(btn) = button_from_u8(button) {
            self.gb.press_button(btn);
        }
    }

    /// Release a button
    pub fn release_button(&mut self, button: u8) {
        if let Some(btn) = button_from_u8(button) {
            self.gb.release_button(btn);
        }
    }

    /// Set button state (pressed or released)
    pub fn set_button(&mut self, button: u8, pressed: bool) {
        if let Some(btn) = button_from_u8(button) {
            self.gb.set_button(btn, pressed);
        }
    }

    /// Read a byte from memory (for debugging)
    pub fn read_byte(&self, addr: u16) -> u8 {
        self.gb.read_byte(addr)
    }

    /// Write a byte to memory (for debugging)
    pub fn write_byte(&mut self, addr: u16, value: u8) {
        self.gb.write_byte(addr, value);
    }

    /// Get LCD status (for debugging)
    pub fn get_lcdc(&self) -> u8 {
        self.gb.read_byte(0xFF40)
    }

    /// Get current scanline (for debugging)
    pub fn get_ly(&self) -> u8 {
        self.gb.read_byte(0xFF44)
    }

    /// Get OAM data for first 10 sprites (for debugging)
    pub fn debug_oam(&self) -> String {
        let mut result = String::new();
        result.push_str("OAM Sprites (first 10):\n");
        for i in 0..10 {
            let base = i * 4;
            let y = self.gb.read_byte(0xFE00 + base);
            let x = self.gb.read_byte(0xFE00 + base + 1);
            let tile = self.gb.read_byte(0xFE00 + base + 2);
            let flags = self.gb.read_byte(0xFE00 + base + 3);
            result.push_str(&format!("  Sprite {}: Y={}, X={}, Tile={:#04X}, Flags={:#04X}\n",
                i, y, x, tile, flags));
        }
        let lcdc = self.get_lcdc();
        result.push_str(&format!("\nLCDC: {:#04X} (Sprites: {})\n",
            lcdc, if lcdc & 0x02 != 0 { "ON" } else { "OFF" }));
        let obp0 = self.gb.read_byte(0xFF48);
        let obp1 = self.gb.read_byte(0xFF49);
        result.push_str(&format!("OBP0: {:#04X}, OBP1: {:#04X}\n", obp0, obp1));
        result
    }

    /// Check if the current cartridge has battery-backed RAM
    /// Returns true for cartridges like MBC1+RAM+Battery, MBC3+RAM+Battery, etc.
    pub fn has_battery(&self) -> bool {
        self.gb.has_battery()
    }

    /// Get battery-backed RAM data for saving to LocalStorage
    /// Returns null/undefined if no battery RAM is present
    /// JavaScript should call this periodically or on important events (V-Blank, etc.)
    pub fn save_battery_ram(&self) -> Option<Vec<u8>> {
        self.gb.save_battery_ram()
    }

    /// Load battery-backed RAM data from LocalStorage
    /// Call this after load_rom() to restore save data
    /// Returns true if data was successfully loaded
    pub fn load_battery_ram(&mut self, data: &[u8]) -> bool {
        self.gb.load_battery_ram(data)
    }
}

/// Convert u8 to Button enum
fn button_from_u8(value: u8) -> Option<Button> {
    match value {
        0 => Some(Button::Right),
        1 => Some(Button::Left),
        2 => Some(Button::Up),
        3 => Some(Button::Down),
        4 => Some(Button::A),
        5 => Some(Button::B),
        6 => Some(Button::Select),
        7 => Some(Button::Start),
        _ => None,
    }
}

/// Log to JavaScript console
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    pub fn log(s: &str);
}

/// Macro for logging to console
#[macro_export]
macro_rules! console_log {
    ($($t:tt)*) => (crate::wasm::log(&format_args!($($t)*).to_string()))
}
