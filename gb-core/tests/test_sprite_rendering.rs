/// Test sprite rendering functionality
use gb_core::GameBoy;

#[test]
fn test_basic_sprite_rendering() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18; // JR
    rom[0x0101] = 0xFE; // -2

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create a sprite tile (tile 1) - solid color 3 (black)
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8010 + i as u16, 0xFF);
        gb.write_byte(0x8011 + i as u16, 0xFF);
    }

    // Set up a sprite in OAM at position (16, 16)
    // OAM format: Y, X, Tile, Flags
    gb.write_byte(0xFE00, 16 + 16); // Y position (add 16)
    gb.write_byte(0xFE01, 16 + 8);  // X position (add 8)
    gb.write_byte(0xFE02, 1);       // Tile 1
    gb.write_byte(0xFE03, 0x00);    // Flags: no flip, palette 0, priority 0

    // Enable LCD, sprites, and background
    gb.write_byte(0xFF40, 0x93); // LCDC: LCD on, sprites on, BG on
    gb.write_byte(0xFF47, 0xE4); // BGP
    gb.write_byte(0xFF48, 0xE4); // OBP0
    gb.write_byte(0xFF49, 0xE4); // OBP1

    // Run for one frame
    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();

    // Check that sprite pixel at (16, 16) is black
    let pixel_offset = (16 * 160 + 16) * 3;
    let pixel = &frame_buffer[pixel_offset..pixel_offset + 3];
    assert_eq!(pixel, &[0x00, 0x00, 0x00], "Sprite pixel should be black");

    // Check that pixel outside sprite area is white (background)
    let pixel_offset_bg = (0 * 160 + 0) * 3;
    let pixel_bg = &frame_buffer[pixel_offset_bg..pixel_offset_bg + 3];
    assert_eq!(pixel_bg, &[0xFF, 0xFF, 0xFF], "Background pixel should be white");
}

#[test]
fn test_sprite_transparency() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18;
    rom[0x0101] = 0xFE;

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create a sprite tile with color 0 (transparent) and color 3
    // Pattern: transparent on left half, black on right half
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8010 + i as u16, 0x0F); // Right 4 pixels are black
        gb.write_byte(0x8011 + i as u16, 0x0F);
    }

    // Create background tile with color 2 (dark gray)
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8020 + i as u16, 0x00);
        gb.write_byte(0x8021 + i as u16, 0xFF);
    }

    // Fill tile map with tile 2 (background)
    for i in 0..32 * 32 {
        gb.write_byte(0x9800 + i, 2);
    }

    // Set up sprite at (16, 16)
    gb.write_byte(0xFE00, 32);
    gb.write_byte(0xFE01, 24);
    gb.write_byte(0xFE02, 1);
    gb.write_byte(0xFE03, 0x00);

    gb.write_byte(0xFF40, 0x93);
    gb.write_byte(0xFF47, 0xE4);
    gb.write_byte(0xFF48, 0xE4);

    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();

    // Left side of sprite (transparent) should show background (dark gray)
    let pixel_offset_left = (16 * 160 + 16) * 3;
    let pixel_left = &frame_buffer[pixel_offset_left..pixel_offset_left + 3];
    assert_eq!(pixel_left, &[0x60, 0x60, 0x60], "Transparent sprite pixel should show background");

    // Right side of sprite should be black
    let pixel_offset_right = (16 * 160 + 20) * 3;
    let pixel_right = &frame_buffer[pixel_offset_right..pixel_offset_right + 3];
    assert_eq!(pixel_right, &[0x00, 0x00, 0x00], "Sprite pixel should be black");
}

#[test]
fn test_sprite_priority() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18;
    rom[0x0101] = 0xFE;

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create sprite tile - all black (color 3)
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8010 + i as u16, 0xFF);
        gb.write_byte(0x8011 + i as u16, 0xFF);
    }

    // Create background tile - all color 1 (light gray)
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8020 + i as u16, 0xFF);
        gb.write_byte(0x8021 + i as u16, 0x00);
    }

    // Fill tile map with tile 2
    for i in 0..32 * 32 {
        gb.write_byte(0x9800 + i, 2);
    }

    // Set up sprite with priority bit set (behind BG)
    gb.write_byte(0xFE00, 32);
    gb.write_byte(0xFE01, 24);
    gb.write_byte(0xFE02, 1);
    gb.write_byte(0xFE03, 0x80); // Priority bit set - sprite behind BG colors 1-3

    gb.write_byte(0xFF40, 0x93);
    gb.write_byte(0xFF47, 0xE4);
    gb.write_byte(0xFF48, 0xE4);

    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();

    // Sprite should be hidden behind BG color 1 (light gray)
    let pixel_offset = (16 * 160 + 16) * 3;
    let pixel = &frame_buffer[pixel_offset..pixel_offset + 3];
    assert_eq!(pixel, &[0xC0, 0xC0, 0xC0], "Sprite with priority should be behind BG color 1");
}

#[test]
fn test_sprite_x_flip() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18;
    rom[0x0101] = 0xFE;

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create a gradient sprite tile: colors 0,1,2,3,3,2,1,0
    // Row 0 only for simplicity
    gb.write_byte(0x8010, 0b01111110); // Low bits
    gb.write_byte(0x8011, 0b00111100); // High bits
    // This creates: 0,1,2,3,3,2,1,0

    // Set up sprite without flip
    gb.write_byte(0xFE00, 32);
    gb.write_byte(0xFE01, 24);
    gb.write_byte(0xFE02, 1);
    gb.write_byte(0xFE03, 0x00); // No flip

    gb.write_byte(0xFF40, 0x93);
    gb.write_byte(0xFF47, 0xE4);
    gb.write_byte(0xFF48, 0xE4);

    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();

    // Check first pixel of sprite (should be color 0 = transparent, shows white BG)
    let pixel_offset_0 = (16 * 160 + 16) * 3;
    let pixel_0 = &frame_buffer[pixel_offset_0..pixel_offset_0 + 3];
    assert_eq!(pixel_0, &[0xFF, 0xFF, 0xFF], "First pixel should be white (color 0 transparent)");

    // Check second pixel (should be color 1 = light gray)
    let pixel_offset_1 = (16 * 160 + 17) * 3;
    let pixel_1 = &frame_buffer[pixel_offset_1..pixel_offset_1 + 3];
    assert_eq!(pixel_1, &[0xC0, 0xC0, 0xC0], "Second pixel should be light gray (color 1)");

    // Now test with X-flip
    gb.reset();
    gb.load_rom(&rom).expect("Failed to load ROM");

    // Recreate sprite
    gb.write_byte(0x8010, 0b01111110);
    gb.write_byte(0x8011, 0b00111100);

    // Set up sprite WITH X-flip
    gb.write_byte(0xFE00, 32);
    gb.write_byte(0xFE01, 24);
    gb.write_byte(0xFE02, 1);
    gb.write_byte(0xFE03, 0x20); // X-flip bit set

    gb.write_byte(0xFF40, 0x93);
    gb.write_byte(0xFF47, 0xE4);
    gb.write_byte(0xFF48, 0xE4);

    gb.step_cycles(70224);

    let frame_buffer2 = gb.frame_buffer();

    // With X-flip, pattern should be reversed
    // Last pixel should now be first (color 0 = transparent)
    let pixel_offset_flipped_0 = (16 * 160 + 16) * 3;
    let pixel_flipped_0 = &frame_buffer2[pixel_offset_flipped_0..pixel_offset_flipped_0 + 3];
    assert_eq!(pixel_flipped_0, &[0xFF, 0xFF, 0xFF], "Flipped first pixel should be white");

    // Second to last should now be second (color 1)
    let pixel_offset_flipped_1 = (16 * 160 + 17) * 3;
    let pixel_flipped_1 = &frame_buffer2[pixel_offset_flipped_1..pixel_offset_flipped_1 + 3];
    assert_eq!(pixel_flipped_1, &[0xC0, 0xC0, 0xC0], "Flipped second pixel should be light gray");
}

#[test]
fn test_sprite_palettes() {
    let mut gb = GameBoy::new();

    let mut rom = vec![0; 0x8000];
    rom[0x0100] = 0x18;
    rom[0x0101] = 0xFE;

    gb.load_rom(&rom).expect("Failed to load ROM");

    // Create sprite with all color 1
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8010 + i as u16, 0xFF);
        gb.write_byte(0x8011 + i as u16, 0x00);
    }

    // Set up sprite using OBP0
    gb.write_byte(0xFE00, 32);
    gb.write_byte(0xFE01, 24);
    gb.write_byte(0xFE02, 1);
    gb.write_byte(0xFE03, 0x00); // Palette 0

    gb.write_byte(0xFF40, 0x93);
    gb.write_byte(0xFF47, 0xE4);
    gb.write_byte(0xFF48, 0xE4); // OBP0: standard palette
    gb.write_byte(0xFF49, 0x1B); // OBP1: inverted palette

    gb.step_cycles(70224);

    let frame_buffer = gb.frame_buffer();

    // With OBP0 (0xE4), color 1 should be light gray
    let pixel_offset = (16 * 160 + 16) * 3;
    let pixel = &frame_buffer[pixel_offset..pixel_offset + 3];
    assert_eq!(pixel, &[0xC0, 0xC0, 0xC0], "Sprite with OBP0 should be light gray");

    // Test with OBP1
    gb.reset();
    gb.load_rom(&rom).expect("Failed to load ROM");

    // Recreate sprite
    for i in (0..16).step_by(2) {
        gb.write_byte(0x8010 + i as u16, 0xFF);
        gb.write_byte(0x8011 + i as u16, 0x00);
    }

    // Use palette 1
    gb.write_byte(0xFE00, 32);
    gb.write_byte(0xFE01, 24);
    gb.write_byte(0xFE02, 1);
    gb.write_byte(0xFE03, 0x10); // Palette 1

    gb.write_byte(0xFF40, 0x93);
    gb.write_byte(0xFF47, 0xE4);
    gb.write_byte(0xFF48, 0xE4);
    gb.write_byte(0xFF49, 0xFC); // OBP1: mostly black

    gb.step_cycles(70224);

    let frame_buffer2 = gb.frame_buffer();

    // With OBP1 (0xFC), color 1 should be black
    let pixel_offset2 = (16 * 160 + 16) * 3;
    let pixel2 = &frame_buffer2[pixel_offset2..pixel_offset2 + 3];
    assert_eq!(pixel2, &[0x00, 0x00, 0x00], "Sprite with OBP1 should be black");
}
