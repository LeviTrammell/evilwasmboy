/// Test basic PPU rendering functionality
use gb_core::GameBoy;

#[test]
fn test_basic_rendering() {
    let mut gb = GameBoy::new();

    // Create a simple test ROM
    let mut rom = vec![0; 0x8000];

    // Entry point at 0x0100 - infinite loop
    rom[0x0100] = 0x18; // JR (relative jump)
    rom[0x0101] = 0xFE; // -2 (loop forever)

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Write directly to VRAM after loading ROM
    // Create a simple tile (tile 1) - all white (color 0)
    for i in 0..16 {
        gb.write_byte(0x8010 + i as u16, 0x00);
    }

    // Create another tile (tile 2) with all color 3 (black)
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8020 + i as u16, 0xFF); // byte1
        gb.write_byte(0x8021 + i as u16, 0xFF); // byte2
    }

    // Set up tile map at 0x9800
    // Create a simple pattern: tile 0, tile 1, tile 2, tile 0, ...
    for i in 0..32 * 32 {
        gb.write_byte(0x9800 + i, (i % 3) as u8);
    }

    // Enable LCD and background
    gb.write_byte(0xFF40, 0x91); // LCDC: LCD on, BG on, tile data at 0x8000
    gb.write_byte(0xFF47, 0xE4); // BGP: standard palette

    // Run for one frame (70224 T-cycles)
    gb.step_cycles(70224);

    // Check that the frame buffer was rendered
    let frame_buffer = gb.frame_buffer();

    // The frame buffer should NOT be all white (which was the initial value)
    let all_white = frame_buffer.iter().all(|&pixel| pixel == 0xFF);
    assert!(!all_white, "Frame buffer should not be all white after rendering");

    // Check specific pixels
    // Pixel at (0, 0) should be from tile 0 (all zeros in default VRAM = color 0 = white)
    let pixel_0_0 = &frame_buffer[0..3];
    assert_eq!(pixel_0_0, &[0xFF, 0xFF, 0xFF], "Pixel (0,0) should be white");

    // Pixel at (8, 0) should be from tile 1 (also white)
    let pixel_8_0_offset = (0 * 160 + 8) * 3;
    let pixel_8_0 = &frame_buffer[pixel_8_0_offset..pixel_8_0_offset + 3];
    assert_eq!(pixel_8_0, &[0xFF, 0xFF, 0xFF], "Pixel (8,0) should be white");

    // Pixel at (16, 0) should be from tile 2 (all color 3 = black)
    let pixel_16_0_offset = (0 * 160 + 16) * 3;
    let pixel_16_0 = &frame_buffer[pixel_16_0_offset..pixel_16_0_offset + 3];
    assert_eq!(pixel_16_0, &[0x00, 0x00, 0x00], "Pixel (16,0) should be black");
}

#[test]
fn test_scroll_registers() {
    let mut gb = GameBoy::new();

    // Create a simple ROM
    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18; // JR
    rom[0x0101] = 0xFE; // -2

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create a distinctive tile pattern (tile 1)
    // First row has color 3 (black), rest is white
    gb.write_byte(0x8010, 0xFF);
    gb.write_byte(0x8011, 0xFF);
    for i in 2..16 {
        gb.write_byte(0x8010 + i, 0x00);
    }

    // Fill tile map with tile 1
    for i in 0..32 * 32 {
        gb.write_byte(0x9800 + i, 1);
    }

    // Enable LCD and background
    gb.write_byte(0xFF40, 0x91);
    gb.write_byte(0xFF47, 0xE4);

    // Set scroll to (8, 8) - offset by one tile
    gb.write_byte(0xFF42, 8); // SCY
    gb.write_byte(0xFF43, 8); // SCX

    // Run for one frame
    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();

    // With scroll (8, 8), the top-left pixel should show content from position (8, 8)
    // which is tile (1, 1), pixel (0, 0) within that tile
    // Since we filled the whole map with tile 1, and tile 1's first row is black, we expect black
    let pixel_0_0 = &frame_buffer[0..3];
    assert_eq!(pixel_0_0, &[0x00, 0x00, 0x00], "Pixel (0,0) should be black (first row of tile 1)");
}

#[test]
fn test_palette() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18; // JR
    rom[0x0101] = 0xFE; // -2

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create tile with color 1
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8010 + i as u16, 0xFF); // All bits set in low byte
        gb.write_byte(0x8011 + i as u16, 0x00); // No bits in high byte = color 1
    }

    // Fill tile map
    for i in 0..32 * 32 {
        gb.write_byte(0x9800 + i, 1);
    }

    gb.write_byte(0xFF40, 0x91);

    // Test with palette 0xE4 (standard)
    gb.write_byte(0xFF47, 0xE4);
    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();
    let pixel_0_0 = &frame_buffer[0..3];
    // Color 1 with palette 0xE4 should be light gray (0xC0)
    assert_eq!(pixel_0_0, &[0xC0, 0xC0, 0xC0], "Color 1 should be light gray");

    // Reset and test with different palette
    gb.reset();
    gb.load_rom(&rom).expect("Failed to load ROM");
    gb.write_byte(0xFF40, 0x91);
    gb.write_byte(0xFF47, 0xFC); // All colors map to black except 0
    gb.step_cycles(70224);

    let frame_buffer2 = gb.frame_buffer();
    let pixel2_0_0 = &frame_buffer2[0..3];
    // Color 1 with palette 0xFC should be black
    assert_eq!(pixel2_0_0, &[0x00, 0x00, 0x00], "Color 1 with 0xFC palette should be black");
}

#[test]
fn test_frame_buffer_api() {
    let gb = GameBoy::new();

    // Check frame buffer size
    let fb = gb.frame_buffer();
    assert_eq!(fb.len(), 160 * 144 * 3, "Frame buffer should be 160x144x3 bytes");

    // Initially all white
    assert!(fb.iter().all(|&b| b == 0xFF), "Initial frame buffer should be white");
}

#[test]
fn test_window_basic_rendering() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18; // JR
    rom[0x0101] = 0xFE; // -2

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create a background tile (tile 1) - all white
    for i in 0..16 {
        gb.write_byte(0x8010 + i as u16, 0x00);
    }

    // Create a window tile (tile 2) - all black
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8020 + i as u16, 0xFF);
        gb.write_byte(0x8021 + i as u16, 0xFF);
    }

    // Fill background tile map with tile 1 (white)
    for i in 0..32 * 32 {
        gb.write_byte(0x9800 + i, 1);
    }

    // Fill window tile map at 0x9C00 with tile 2 (black)
    for i in 0..32 * 32 {
        gb.write_byte(0x9C00 + i, 2);
    }

    // Enable LCD, background, and window
    // LCDC: bit 7 = LCD on, bit 6 = window tilemap at 0x9C00, bit 5 = window on, bit 4 = tile data at 0x8000, bit 0 = BG on
    gb.write_byte(0xFF40, 0xF1); // 11110001: LCD on, window on, window at 0x9C00, tile data at 0x8000 (unsigned), BG on
    gb.write_byte(0xFF47, 0xE4); // Standard palette

    // Position window at (0, 0) -> WX=7, WY=0
    gb.write_byte(0xFF4A, 0); // WY = 0
    gb.write_byte(0xFF4B, 7); // WX = 7 (screen position 0)

    // Run for one frame
    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();

    // Top-left pixel should be black (from window)
    let pixel_0_0 = &frame_buffer[0..3];
    assert_eq!(pixel_0_0, &[0x00, 0x00, 0x00], "Pixel (0,0) should be black (from window)");

    // Pixel at (159, 143) should also be black (window covers whole screen)
    let pixel_159_143_offset = (143 * 160 + 159) * 3;
    let pixel_159_143 = &frame_buffer[pixel_159_143_offset..pixel_159_143_offset + 3];
    assert_eq!(pixel_159_143, &[0x00, 0x00, 0x00], "Pixel (159,143) should be black (from window)");
}

#[test]
fn test_window_position() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18; // JR
    rom[0x0101] = 0xFE; // -2

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create background tile (tile 1) - all white
    for i in 0..16 {
        gb.write_byte(0x8010 + i as u16, 0x00);
    }

    // Create window tile (tile 2) - all black
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8020 + i as u16, 0xFF);
        gb.write_byte(0x8021 + i as u16, 0xFF);
    }

    // Fill background with white
    for i in 0..32 * 32 {
        gb.write_byte(0x9800 + i, 1);
    }

    // Fill window with black
    for i in 0..32 * 32 {
        gb.write_byte(0x9C00 + i, 2);
    }

    // Enable LCD, BG, and window
    gb.write_byte(0xFF40, 0xF1); // Bit 4 = 1 for unsigned tile addressing
    gb.write_byte(0xFF47, 0xE4);

    // Position window at screen position (80, 40) -> WX=87, WY=40
    gb.write_byte(0xFF4A, 40); // WY = 40
    gb.write_byte(0xFF4B, 87); // WX = 87 (screen position 80)

    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();

    // Pixel at (0, 0) should be white (background, before window)
    let pixel_0_0 = &frame_buffer[0..3];
    assert_eq!(pixel_0_0, &[0xFF, 0xFF, 0xFF], "Pixel (0,0) should be white (background)");

    // Pixel at (79, 39) should be white (background, just before window)
    let pixel_79_39_offset = (39 * 160 + 79) * 3;
    let pixel_79_39 = &frame_buffer[pixel_79_39_offset..pixel_79_39_offset + 3];
    assert_eq!(pixel_79_39, &[0xFF, 0xFF, 0xFF], "Pixel (79,39) should be white (background)");

    // Pixel at (80, 40) should be black (window starts here)
    let pixel_80_40_offset = (40 * 160 + 80) * 3;
    let pixel_80_40 = &frame_buffer[pixel_80_40_offset..pixel_80_40_offset + 3];
    assert_eq!(pixel_80_40, &[0x00, 0x00, 0x00], "Pixel (80,40) should be black (window)");

    // Pixel at (159, 143) should be black (window area)
    let pixel_159_143_offset = (143 * 160 + 159) * 3;
    let pixel_159_143 = &frame_buffer[pixel_159_143_offset..pixel_159_143_offset + 3];
    assert_eq!(pixel_159_143, &[0x00, 0x00, 0x00], "Pixel (159,143) should be black (window)");
}

#[test]
fn test_window_with_scrolling_background() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18; // JR
    rom[0x0101] = 0xFE; // -2

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create checkerboard pattern in background
    // Tile 1 - white
    for i in 0..16 {
        gb.write_byte(0x8010 + i as u16, 0x00);
    }
    // Tile 2 - black
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8020 + i as u16, 0xFF);
        gb.write_byte(0x8021 + i as u16, 0xFF);
    }

    // Checkerboard background
    for y in 0..32 {
        for x in 0..32 {
            let tile = if (x + y) % 2 == 0 { 1 } else { 2 };
            gb.write_byte(0x9800 + (y * 32 + x), tile);
        }
    }

    // Solid light gray window (tile 3)
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8030 + i as u16, 0xFF);
        gb.write_byte(0x8031 + i as u16, 0x00);
    }

    // Fill window map with tile 3
    for i in 0..32 * 32 {
        gb.write_byte(0x9C00 + i, 3);
    }

    gb.write_byte(0xFF40, 0xF1); // Window and BG enabled, unsigned tile addressing
    gb.write_byte(0xFF47, 0xE4); // Standard palette

    // Scroll background
    gb.write_byte(0xFF42, 8);  // SCY = 8
    gb.write_byte(0xFF43, 16); // SCX = 16

    // Window at (0, 0) - should NOT scroll with background
    gb.write_byte(0xFF4A, 0); // WY = 0
    gb.write_byte(0xFF4B, 7); // WX = 7

    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();

    // Entire screen should be light gray (window covers all and doesn't scroll)
    // Color 1 (light gray) = 0xC0 with standard palette
    let pixel_0_0 = &frame_buffer[0..3];
    assert_eq!(pixel_0_0, &[0xC0, 0xC0, 0xC0], "Window should not scroll with background");
}

#[test]
fn test_window_enable_disable() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18; // JR
    rom[0x0101] = 0xFE; // -2

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Background - white
    for i in 0..16 {
        gb.write_byte(0x8010 + i as u16, 0x00);
    }
    for i in 0..32 * 32 {
        gb.write_byte(0x9800 + i, 1);
    }

    // Window - black
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8020 + i as u16, 0xFF);
        gb.write_byte(0x8021 + i as u16, 0xFF);
    }
    for i in 0..32 * 32 {
        gb.write_byte(0x9C00 + i, 2);
    }

    // Window disabled (bit 5 = 0)
    gb.write_byte(0xFF40, 0xD1); // 11010001: LCD on, window OFF, bit 4=1 for unsigned addressing
    gb.write_byte(0xFF47, 0xE4);
    gb.write_byte(0xFF4A, 0);
    gb.write_byte(0xFF4B, 7);

    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();
    let pixel_0_0 = &frame_buffer[0..3];
    assert_eq!(pixel_0_0, &[0xFF, 0xFF, 0xFF], "Window disabled, should show background (white)");

    // Now enable window
    gb.write_byte(0xFF40, 0xF1); // Enable window, unsigned addressing
    gb.step_cycles(70224);

    let frame_buffer2 = gb.frame_buffer();
    let pixel2_0_0 = &frame_buffer2[0..3];
    assert_eq!(pixel2_0_0, &[0x00, 0x00, 0x00], "Window enabled, should show window (black)");
}

#[test]
fn test_window_line_counter() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18; // JR
    rom[0x0101] = 0xFE; // -2

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create tiles with different patterns for each row
    // Tile 0 - all white (color 0)
    for i in 0..16 {
        gb.write_byte(0x8000 + i as u16, 0x00);
    }

    // Tile 1 - all black (color 3)
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8010 + i as u16, 0xFF);
        gb.write_byte(0x8011 + i as u16, 0xFF);
    }

    // Set up window tile map - first row with tile 1 (black), second row with tile 0 (white)
    for x in 0..32 {
        gb.write_byte(0x9C00 + x, 1); // First row - black
    }
    for x in 0..32 {
        gb.write_byte(0x9C00 + 32 + x, 0); // Second row - white
    }

    gb.write_byte(0xFF40, 0xF1); // Window enabled, unsigned tile addressing
    gb.write_byte(0xFF47, 0xE4);

    // Window starts at Y=8 (skip first 8 scanlines)
    gb.write_byte(0xFF4A, 8);  // WY = 8
    gb.write_byte(0xFF4B, 7);  // WX = 7

    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();

    // Row 0-7 should be background (white, since BG is enabled but empty)
    let pixel_0_0 = &frame_buffer[0..3];
    assert_eq!(pixel_0_0, &[0xFF, 0xFF, 0xFF], "Row 0 should be background");

    // Row 8-15 should be from window's first tile row (black)
    let pixel_0_8_offset = (8 * 160) * 3;
    let pixel_0_8 = &frame_buffer[pixel_0_8_offset..pixel_0_8_offset + 3];
    assert_eq!(pixel_0_8, &[0x00, 0x00, 0x00], "Row 8 should be black (window row 0)");

    // Row 16-23 should be from window's second tile row (white)
    let pixel_0_16_offset = (16 * 160) * 3;
    let pixel_0_16 = &frame_buffer[pixel_0_16_offset..pixel_0_16_offset + 3];
    assert_eq!(pixel_0_16, &[0xFF, 0xFF, 0xFF], "Row 16 should be white (window row 8)");
}
