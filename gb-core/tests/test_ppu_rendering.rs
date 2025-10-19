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
