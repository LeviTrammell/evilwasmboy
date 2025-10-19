/// Test with dmg-acid2 PPU rendering accuracy test
use gb_core::GameBoy;
use std::path::PathBuf;

fn test_rom_path(filename: &str) -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.pop(); // Go up to workspace root
    path.push("test_roms");
    path.push("misc");
    path.push(filename);
    path
}

#[test]
#[ignore] // Ignore by default - run with: cargo test --test test_dmg_acid2 -- --ignored
fn test_dmg_acid2() {
    let rom_path = test_rom_path("dmg-acid2.gb");

    if !rom_path.exists() {
        eprintln!("⚠️  Test ROM not found: {:?}", rom_path);
        eprintln!("   Run: ./scripts/download_test_roms.sh");
        panic!("ROM not found");
    }

    let rom_data = std::fs::read(&rom_path).expect("Failed to read ROM");

    let mut gb = GameBoy::new();
    gb.load_rom(&rom_data).expect("Failed to load ROM");

    // dmg-acid2 needs to run for a bit to render the test pattern
    // The ROM enables LCD and sprites during V-Blank partway through execution
    // Running 180 frames (~3 seconds) should be enough for initialization and rendering
    for _ in 0..180 {
        gb.step_cycles(70224); // One frame (~16.7ms per frame, so 180 frames ≈ 3 seconds)
    }

    // Check LCD status
    let lcdc = gb.read_byte(0xFF40);

    println!("LCDC: {:#04X} (LCD enabled: {}, BG enabled: {}, Sprites enabled: {})",
        lcdc, (lcdc & 0x80) != 0, (lcdc & 0x01) != 0, (lcdc & 0x02) != 0);

    // Get frame buffer
    let frame_buffer = gb.frame_buffer();

    // Export as PNG for visual inspection (if image-export feature is enabled)
    #[cfg(feature = "image-export")]
    {
        let png_data = gb.screenshot_png().expect("Failed to create PNG");
        let output_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("dmg_acid2_output.png");
        std::fs::write(&output_path, &png_data).expect("Failed to write PNG");
        println!("✓ Screenshot saved to: {:?}", output_path);
    }

    // Basic sanity checks
    // The frame buffer should not be all white or all black
    let all_white = frame_buffer.iter().all(|&b| b == 0xFF);
    let all_black = frame_buffer.iter().all(|&b| b == 0x00);

    if all_white {
        println!("⚠️  WARNING: Frame is all white - LCD might be disabled or not initialized yet");
        println!("   This is expected for dmg-acid2 which may need more time to render");
    }
    if all_black {
        println!("⚠️  WARNING: Frame is all black");
    }

    // Check that there's actual content rendered
    let mut color_count = [0u32; 4]; // Count pixels of each shade
    for chunk in frame_buffer.chunks_exact(3) {
        match chunk[0] {
            0xFF => color_count[0] += 1, // White
            0xC0 => color_count[1] += 1, // Light gray
            0x60 => color_count[2] += 1, // Dark gray
            0x00 => color_count[3] += 1, // Black
            _ => {} // Other colors (shouldn't happen with standard palette)
        }
    }

    println!("Color distribution:");
    println!("  White:      {}", color_count[0]);
    println!("  Light gray: {}", color_count[1]);
    println!("  Dark gray:  {}", color_count[2]);
    println!("  Black:      {}", color_count[3]);

    // dmg-acid2 should use multiple colors
    let colors_used = color_count.iter().filter(|&&c| c > 0).count();
    assert!(
        colors_used >= 2,
        "dmg-acid2 should use at least 2 different colors, found {}",
        colors_used
    );

    println!("✓ dmg-acid2 rendered with {} different colors", colors_used);
    println!("✓ For visual validation, compare the output with the reference image:");
    println!("  https://github.com/mattcurrie/dmg-acid2/blob/master/reference-dmg.png");
}

#[test]
fn test_dmg_acid2_rom_loads() {
    let rom_path = test_rom_path("dmg-acid2.gb");

    if !rom_path.exists() {
        eprintln!("⚠️  Skipping test - ROM not found: {:?}", rom_path);
        return;
    }

    let rom_data = std::fs::read(&rom_path).expect("Failed to read ROM");
    let mut gb = GameBoy::new();

    // Should load without errors
    gb.load_rom(&rom_data).expect("Failed to load ROM");

    // Should be able to step without crashing
    for _ in 0..1000 {
        gb.step();
    }
}
