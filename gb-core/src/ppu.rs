/// GameBoy Picture Processing Unit (PPU)
///
/// The PPU is responsible for rendering graphics to a 160×144 pixel display.
/// It operates in sync with the CPU, cycling through 4 modes per scanline.

const SCREEN_WIDTH: usize = 160;
const SCREEN_HEIGHT: usize = 144;
const TOTAL_SCANLINES: u8 = 154;

// PPU mode timing (in T-cycles)
const MODE_2_CYCLES: u32 = 80;  // OAM scan
const MODE_3_CYCLES: u32 = 172; // Drawing pixels
const MODE_0_CYCLES: u32 = 204; // H-Blank
const SCANLINE_CYCLES: u32 = 456; // Total cycles per scanline

/// PPU Mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PpuMode {
    HBlank = 0,      // Mode 0: Horizontal blank
    VBlank = 1,      // Mode 1: Vertical blank
    OamScan = 2,     // Mode 2: Searching OAM
    Drawing = 3,     // Mode 3: Transferring data to LCD
}

impl From<u8> for PpuMode {
    fn from(value: u8) -> Self {
        match value & 0x03 {
            0 => PpuMode::HBlank,
            1 => PpuMode::VBlank,
            2 => PpuMode::OamScan,
            3 => PpuMode::Drawing,
            _ => unreachable!(),
        }
    }
}

/// Sprite attributes from OAM
#[derive(Debug, Clone, Copy)]
struct Sprite {
    y: u8,           // Y position on screen (minus 16)
    x: u8,           // X position on screen (minus 8)
    tile_index: u8,  // Tile number
    flags: u8,       // Attributes: priority, y-flip, x-flip, palette
}

impl Sprite {
    fn from_oam(oam: &[u8], index: usize) -> Self {
        let base = index * 4;
        Self {
            y: oam[base],
            x: oam[base + 1],
            tile_index: oam[base + 2],
            flags: oam[base + 3],
        }
    }

    fn priority(&self) -> bool {
        self.flags & 0x80 != 0 // Bit 7: 0 = above BG, 1 = behind BG colors 1-3
    }

    fn y_flip(&self) -> bool {
        self.flags & 0x40 != 0
    }

    fn x_flip(&self) -> bool {
        self.flags & 0x20 != 0
    }

    fn palette(&self) -> u8 {
        if self.flags & 0x10 != 0 { 1 } else { 0 } // Bit 4: 0 = OBP0, 1 = OBP1
    }

    /// Check if this sprite is visible on the given scanline
    fn is_on_scanline(&self, ly: u8, sprite_height: u8) -> bool {
        let sprite_y = self.y as i16 - 16;
        let ly_i16 = ly as i16;
        ly_i16 >= sprite_y && ly_i16 < sprite_y + sprite_height as i16
    }

    /// Get the row within this sprite for the given scanline
    fn get_sprite_row(&self, ly: u8, sprite_height: u8) -> u8 {
        let mut row = (ly as i16 - (self.y as i16 - 16)) as u8;
        if self.y_flip() {
            row = sprite_height - 1 - row;
        }
        row
    }
}

/// PPU (Picture Processing Unit)
#[derive(Debug, Clone)]
pub struct Ppu {
    // Video RAM (8KB)
    pub vram: [u8; 0x2000],

    // OAM - Object Attribute Memory (160 bytes, 40 sprites)
    pub oam: [u8; 0xA0],

    // LCD Control Register (0xFF40)
    pub lcdc: u8,

    // LCD Status Register (0xFF41)
    pub stat: u8,

    // Scroll registers
    pub scy: u8,  // 0xFF42 - Scroll Y
    pub scx: u8,  // 0xFF43 - Scroll X

    // LY register (0xFF44) - Current scanline being drawn
    pub ly: u8,

    // LYC register (0xFF45) - LY Compare
    pub lyc: u8,

    // Palette registers
    pub bgp: u8,   // 0xFF47 - Background Palette
    pub obp0: u8,  // 0xFF48 - Object Palette 0
    pub obp1: u8,  // 0xFF49 - Object Palette 1

    // Window position registers
    pub wy: u8,    // 0xFF4A - Window Y
    pub wx: u8,    // 0xFF4B - Window X

    // Internal state
    pub mode: PpuMode,
    pub mode_cycles: u32,  // Cycles spent in current mode

    // Frame buffer (160×144×3 RGB)
    pub frame_buffer: [u8; SCREEN_WIDTH * SCREEN_HEIGHT * 3],

    // Internal window line counter
    window_line_counter: u8,
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            vram: [0; 0x2000],
            oam: [0; 0xA0],
            lcdc: 0x93, // LCD enabled, BG on, Sprites on
            stat: 0x00,
            scy: 0,
            scx: 0,
            ly: 0,
            lyc: 0,
            bgp: 0xFC,  // Default palette
            obp0: 0xE4, // Default sprite palette (proper grayscale)
            obp1: 0xE4, // Default sprite palette (proper grayscale)
            wy: 0,
            wx: 0,
            mode: PpuMode::OamScan,
            mode_cycles: 0,
            frame_buffer: [0xFF; SCREEN_WIDTH * SCREEN_HEIGHT * 3], // White screen initially
            window_line_counter: 0,
        }
    }

    /// Check if LCD is enabled
    #[inline]
    pub fn is_lcd_enabled(&self) -> bool {
        self.lcdc & 0x80 != 0
    }

    /// Check if background is enabled
    #[inline]
    pub fn is_bg_enabled(&self) -> bool {
        self.lcdc & 0x01 != 0
    }

    /// Check if window is enabled
    #[inline]
    pub fn is_window_enabled(&self) -> bool {
        self.lcdc & 0x20 != 0
    }

    /// Check if sprites are enabled
    #[inline]
    pub fn is_sprites_enabled(&self) -> bool {
        self.lcdc & 0x02 != 0
    }

    /// Get sprite size (8×8 or 8×16)
    #[inline]
    pub fn sprite_height(&self) -> u8 {
        if self.lcdc & 0x04 != 0 { 16 } else { 8 }
    }

    /// Get background tile map address (0x9800 or 0x9C00)
    #[inline]
    fn bg_tile_map_base(&self) -> u16 {
        if self.lcdc & 0x08 != 0 {
            0x9C00
        } else {
            0x9800
        }
    }

    /// Get window tile map address
    #[inline]
    fn window_tile_map_base(&self) -> u16 {
        if self.lcdc & 0x40 != 0 {
            0x9C00
        } else {
            0x9800
        }
    }

    /// Get tile data addressing mode
    /// Returns (base_addr, is_signed)
    #[inline]
    fn tile_data_base(&self) -> (u16, bool) {
        if self.lcdc & 0x10 != 0 {
            // Unsigned mode: tiles 0-255 at 0x8000-0x8FFF
            (0x8000, false)
        } else {
            // Signed mode: tiles -128 to 127 at 0x8800-0x97FF
            (0x9000, true)
        }
    }

    /// Read a tile from VRAM
    /// Each tile is 8×8 pixels, 2 bits per pixel = 16 bytes
    /// Returns array of color indices (0-3) for an 8-pixel row
    fn get_tile_row(&self, tile_index: u8, row: u8, signed: bool) -> [u8; 8] {
        let tile_addr = if signed {
            // Signed addressing: -128 to 127, base at 0x8800
            let signed_index = tile_index as i8 as i16;
            (0x9000u16 as i16 + (signed_index * 16) + (row as i16 * 2)) as u16
        } else {
            // Unsigned addressing: 0 to 255, base at 0x8000
            0x8000u16 + (tile_index as u16 * 16) + (row as u16 * 2)
        };

        // Convert VRAM address to internal array index
        let vram_index = (tile_addr - 0x8000) as usize;

        // Read two bytes for this row
        let byte1 = self.vram[vram_index];
        let byte2 = self.vram[vram_index + 1];

        // Decode pixels (bit 7 is leftmost pixel)
        let mut pixels = [0u8; 8];
        for i in 0..8 {
            let bit = 7 - i;
            let low_bit = (byte1 >> bit) & 1;
            let high_bit = (byte2 >> bit) & 1;
            pixels[i] = (high_bit << 1) | low_bit;
        }

        pixels
    }

    /// Convert a 2-bit color value to RGB using a palette
    fn apply_palette(&self, color: u8, palette: u8) -> [u8; 3] {
        // Extract 2-bit color from palette
        let palette_color = (palette >> (color * 2)) & 0x03;

        // Map to RGB grayscale (DMG has 4 shades of gray)
        match palette_color {
            0 => [0xFF, 0xFF, 0xFF], // White
            1 => [0xC0, 0xC0, 0xC0], // Light gray
            2 => [0x60, 0x60, 0x60], // Dark gray
            3 => [0x00, 0x00, 0x00], // Black
            _ => unreachable!(),
        }
    }

    /// Render a single scanline
    fn render_scanline(&mut self) {
        if !self.is_lcd_enabled() {
            // LCD is off, screen should be white
            return;
        }

        let y = self.ly as usize;
        if y >= SCREEN_HEIGHT {
            return; // V-blank period
        }

        // Create a buffer to track background colors for sprite priority
        let mut bg_colors = [0u8; SCREEN_WIDTH];

        // Render background
        if self.is_bg_enabled() {
            self.render_background_line(y, &mut bg_colors);
        } else {
            // Background disabled, fill with white
            let line_start = y * SCREEN_WIDTH * 3;
            for x in 0..SCREEN_WIDTH {
                let pixel_offset = line_start + x * 3;
                self.frame_buffer[pixel_offset] = 0xFF;
                self.frame_buffer[pixel_offset + 1] = 0xFF;
                self.frame_buffer[pixel_offset + 2] = 0xFF;
                bg_colors[x] = 0; // All white
            }
        }

        // Render window (replaces background where visible)
        let window_rendered = self.render_window_line(y, &mut bg_colors);

        // Increment window line counter if window was rendered on this scanline
        if window_rendered {
            self.window_line_counter = self.window_line_counter.wrapping_add(1);
        }

        // Render sprites
        if self.is_sprites_enabled() {
            self.render_sprites_line(y, &bg_colors);
        }
    }

    /// Render sprites for a single scanline
    fn render_sprites_line(&mut self, y: usize, bg_colors: &[u8; SCREEN_WIDTH]) {
        let sprite_height = self.sprite_height();
        let ly = self.ly;

        // Collect all sprites on this scanline (max 10)
        let mut sprites_on_line = Vec::with_capacity(10);

        for i in 0..40 {
            let sprite = Sprite::from_oam(&self.oam, i);
            if sprite.is_on_scanline(ly, sprite_height) {
                sprites_on_line.push((i, sprite));
                if sprites_on_line.len() >= 10 {
                    break; // Max 10 sprites per scanline (first 10 found in OAM order)
                }
            }
        }

        // Sort by X coordinate (lower X = higher priority in case of overlap)
        // On DMG, sprites with lower OAM index have priority when X is equal
        sprites_on_line.sort_by_key(|(index, sprite)| (sprite.x, *index));

        // Render sprites back-to-front (reverse order for proper overlap)
        for (_, sprite) in sprites_on_line.iter().rev() {
            self.render_sprite(y, sprite, bg_colors, sprite_height);
        }
    }

    /// Render a single sprite on a scanline
    fn render_sprite(&mut self, y: usize, sprite: &Sprite, bg_colors: &[u8; SCREEN_WIDTH], sprite_height: u8) {
        // Get sprite row to render
        let sprite_row = sprite.get_sprite_row(self.ly, sprite_height);

        // Get tile index (for 8x16, use tile_index & 0xFE for top, | 0x01 for bottom)
        let tile_index = if sprite_height == 16 {
            if sprite_row < 8 {
                sprite.tile_index & 0xFE
            } else {
                sprite.tile_index | 0x01
            }
        } else {
            sprite.tile_index
        };

        let tile_row = sprite_row % 8;

        // Get tile pixels (always use unsigned addressing for sprites)
        let tile_pixels = self.get_tile_row(tile_index, tile_row, false);

        // Get sprite palette
        let palette = if sprite.palette() == 0 {
            self.obp0
        } else {
            self.obp1
        };

        // Render each pixel of the sprite
        for pixel_x in 0..8 {
            // Calculate screen X position
            let screen_x = sprite.x as i16 - 8 + pixel_x;

            if screen_x < 0 || screen_x >= SCREEN_WIDTH as i16 {
                continue; // Off screen
            }

            let screen_x = screen_x as usize;

            // Apply X-flip
            let tile_pixel_x = if sprite.x_flip() {
                7 - pixel_x
            } else {
                pixel_x
            } as usize;

            let color = tile_pixels[tile_pixel_x];

            // Color 0 is transparent for sprites
            if color == 0 {
                continue;
            }

            // Check sprite priority
            // If priority bit is set (1), sprite is behind BG colors 1-3
            if sprite.priority() && bg_colors[screen_x] != 0 {
                continue; // BG has priority
            }

            // Apply sprite palette and render
            let rgb = self.apply_palette(color, palette);
            let pixel_offset = (y * SCREEN_WIDTH + screen_x) * 3;
            self.frame_buffer[pixel_offset] = rgb[0];
            self.frame_buffer[pixel_offset + 1] = rgb[1];
            self.frame_buffer[pixel_offset + 2] = rgb[2];
        }
    }

    /// Render background for a single scanline
    fn render_background_line(&mut self, y: usize, bg_colors: &mut [u8; SCREEN_WIDTH]) {
        let (_tile_data_base, signed) = self.tile_data_base();
        let tile_map_base = self.bg_tile_map_base();

        // Apply scroll offset
        let scroll_y = self.scy.wrapping_add(y as u8);
        let tile_row = scroll_y / 8;  // Which row of tiles (0-31)
        let tile_pixel_row = scroll_y % 8;  // Which pixel row within the tile (0-7)

        for x in 0..SCREEN_WIDTH {
            // Apply scroll offset
            let scroll_x = self.scx.wrapping_add(x as u8);
            let tile_col = scroll_x / 8;  // Which column of tiles (0-31)
            let tile_pixel_col = scroll_x % 8;  // Which pixel within the tile (0-7)

            // Get tile index from tile map
            let tile_map_addr = tile_map_base + (tile_row as u16 * 32) + tile_col as u16;
            let tile_map_index = (tile_map_addr - 0x9800).min(0x7FF) as usize;

            // Read tile index from VRAM (treating tile map as part of VRAM)
            // Tile map is at 0x9800-0x9FFF, which is 0x1800-0x1FFF in our VRAM array
            let vram_tile_map_index = 0x1800 + tile_map_index;
            let tile_index = self.vram[vram_tile_map_index];

            // Get the pixel color from the tile
            let tile_row_pixels = self.get_tile_row(tile_index, tile_pixel_row, signed);
            let color_index = tile_row_pixels[tile_pixel_col as usize];

            // Store BG color for sprite priority
            bg_colors[x] = color_index;

            // Apply background palette
            let rgb = self.apply_palette(color_index, self.bgp);

            // Write to frame buffer
            let pixel_offset = (y * SCREEN_WIDTH + x) * 3;
            self.frame_buffer[pixel_offset] = rgb[0];
            self.frame_buffer[pixel_offset + 1] = rgb[1];
            self.frame_buffer[pixel_offset + 2] = rgb[2];
        }
    }

    /// Render window for a single scanline
    /// Returns true if the window was rendered on this scanline
    fn render_window_line(&mut self, y: usize, bg_colors: &mut [u8; SCREEN_WIDTH]) -> bool {
        // Check if window is enabled
        if !self.is_window_enabled() {
            return false;
        }

        // Check if window is visible on this scanline
        if self.ly < self.wy {
            return false; // Haven't reached window's start line yet
        }

        // WX=0-6 means window starts off-screen (WX-7 would be negative)
        // WX=167+ means window is completely off-screen to the right
        if self.wx >= 167 {
            return false;
        }

        let (_tile_data_base, signed) = self.tile_data_base();
        let tile_map_base = self.window_tile_map_base();

        // Window uses its internal line counter (not affected by scroll)
        let window_row = self.window_line_counter;
        let tile_row = window_row / 8;  // Which row of tiles (0-31)
        let tile_pixel_row = window_row % 8;  // Which pixel row within the tile (0-7)

        // Window X position on screen (WX=7 means window starts at x=0)
        let window_x_start = if self.wx >= 7 {
            (self.wx - 7) as usize
        } else {
            0
        };

        // Render window pixels from window_x_start to screen edge
        for screen_x in window_x_start..SCREEN_WIDTH {
            // Position within the window (0-based from window's left edge)
            let window_x = screen_x - window_x_start;

            let tile_col = (window_x / 8) as u8;  // Which column of tiles
            let tile_pixel_col = (window_x % 8) as u8;  // Which pixel within the tile

            // Get tile index from window tile map
            let tile_map_addr = tile_map_base + (tile_row as u16 * 32) + tile_col as u16;
            let tile_map_index = (tile_map_addr - 0x9800).min(0x7FF) as usize;

            // Read tile index from VRAM
            let vram_tile_map_index = 0x1800 + tile_map_index;
            let tile_index = self.vram[vram_tile_map_index];

            // Get the pixel color from the tile
            let tile_row_pixels = self.get_tile_row(tile_index, tile_pixel_row, signed);
            let color_index = tile_row_pixels[tile_pixel_col as usize];

            // Update BG color for sprite priority (window pixels count as BG)
            bg_colors[screen_x] = color_index;

            // Apply background palette (window uses same palette as background)
            let rgb = self.apply_palette(color_index, self.bgp);

            // Write to frame buffer
            let pixel_offset = (y * SCREEN_WIDTH + screen_x) * 3;
            self.frame_buffer[pixel_offset] = rgb[0];
            self.frame_buffer[pixel_offset + 1] = rgb[1];
            self.frame_buffer[pixel_offset + 2] = rgb[2];
        }

        true // Window was rendered
    }

    /// Update PPU for a given number of cycles
    /// Returns true if entering V-Blank (frame complete)
    pub fn step(&mut self, cycles: u32) -> bool {
        if !self.is_lcd_enabled() {
            // LCD is off, PPU is inactive
            return false;
        }

        self.mode_cycles += cycles;
        let mut entered_vblank = false;

        // Process PPU mode state machine
        loop {
            match self.mode {
                PpuMode::OamScan => {
                    if self.mode_cycles >= MODE_2_CYCLES {
                        self.mode_cycles -= MODE_2_CYCLES;
                        self.mode = PpuMode::Drawing;
                        self.update_stat_mode();
                    } else {
                        break;
                    }
                }
                PpuMode::Drawing => {
                    if self.mode_cycles >= MODE_3_CYCLES {
                        self.mode_cycles -= MODE_3_CYCLES;

                        // Render this scanline
                        self.render_scanline();

                        self.mode = PpuMode::HBlank;
                        self.update_stat_mode();
                    } else {
                        break;
                    }
                }
                PpuMode::HBlank => {
                    if self.mode_cycles >= MODE_0_CYCLES {
                        self.mode_cycles -= MODE_0_CYCLES;

                        // Move to next scanline
                        self.ly += 1;
                        self.check_lyc();

                        if self.ly >= SCREEN_HEIGHT as u8 {
                            // Enter V-Blank
                            self.mode = PpuMode::VBlank;
                            entered_vblank = true;
                            self.update_stat_mode();
                        } else {
                            // Next scanline
                            self.mode = PpuMode::OamScan;
                            self.update_stat_mode();
                        }
                    } else {
                        break;
                    }
                }
                PpuMode::VBlank => {
                    if self.mode_cycles >= SCANLINE_CYCLES {
                        self.mode_cycles -= SCANLINE_CYCLES;
                        self.ly += 1;
                        self.check_lyc();

                        if self.ly >= TOTAL_SCANLINES {
                            // Start new frame
                            self.ly = 0;
                            self.window_line_counter = 0;
                            self.mode = PpuMode::OamScan;
                            self.check_lyc();
                            self.update_stat_mode();
                        }
                    } else {
                        break;
                    }
                }
            }
        }

        entered_vblank
    }

    /// Update STAT register with current mode
    fn update_stat_mode(&mut self) {
        self.stat = (self.stat & 0xFC) | (self.mode as u8);
    }

    /// Check LYC=LY and set STAT flag
    fn check_lyc(&mut self) {
        if self.ly == self.lyc {
            self.stat |= 0x04; // Set coincidence flag
        } else {
            self.stat &= !0x04; // Clear coincidence flag
        }
    }

    /// Get reference to frame buffer
    pub fn frame_buffer(&self) -> &[u8; SCREEN_WIDTH * SCREEN_HEIGHT * 3] {
        &self.frame_buffer
    }

    /// Reset PPU state
    pub fn reset(&mut self) {
        *self = Ppu::new();
    }
}

impl Default for Ppu {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ppu_creation() {
        let ppu = Ppu::new();
        assert_eq!(ppu.ly, 0);
        assert_eq!(ppu.mode, PpuMode::OamScan);
    }

    #[test]
    fn test_tile_decoding() {
        let mut ppu = Ppu::new();

        // Create a test tile pattern (checkerboard)
        // Each tile is 16 bytes (8 rows × 2 bytes)
        // Color value = (high_bit << 1) | low_bit
        // For color 2: low=0, high=1, so byte1=0x00, byte2=0xAA
        let tile_data = [
            0b00000000, 0b10101010,  // Row 0: pattern 2,0,2,0,2,0,2,0
            0b00000000, 0b01010101,  // Row 1: pattern 0,2,0,2,0,2,0,2
            0b00000000, 0b10101010,  // Row 2
            0b00000000, 0b01010101,  // Row 3
            0b00000000, 0b10101010,  // Row 4
            0b00000000, 0b01010101,  // Row 5
            0b00000000, 0b10101010,  // Row 6
            0b00000000, 0b01010101,  // Row 7
        ];

        // Write test tile to VRAM at tile 0
        ppu.vram[0..16].copy_from_slice(&tile_data);

        // Read first row
        let pixels = ppu.get_tile_row(0, 0, false);
        assert_eq!(pixels, [2, 0, 2, 0, 2, 0, 2, 0]);

        // Read second row
        let pixels = ppu.get_tile_row(0, 1, false);
        assert_eq!(pixels, [0, 2, 0, 2, 0, 2, 0, 2]);
    }

    #[test]
    fn test_palette_application() {
        let ppu = Ppu::new();

        // Test standard palette (0xE4 = 11100100)
        // This encodes the standard DMG palette:
        // Color 0 (bits 0-1): 00 -> white
        // Color 1 (bits 2-3): 01 -> light gray
        // Color 2 (bits 4-5): 10 -> dark gray
        // Color 3 (bits 6-7): 11 -> black

        assert_eq!(ppu.apply_palette(0, 0xE4), [0xFF, 0xFF, 0xFF]);
        assert_eq!(ppu.apply_palette(1, 0xE4), [0xC0, 0xC0, 0xC0]);
        assert_eq!(ppu.apply_palette(2, 0xE4), [0x60, 0x60, 0x60]);
        assert_eq!(ppu.apply_palette(3, 0xE4), [0x00, 0x00, 0x00]);
    }
}
