/// Headless Performance Benchmark
///
/// Demonstrates running the emulator at maximum speed without any rendering.
/// This is perfect for AI/ML training where you want to run thousands/millions
/// of frames as fast as possible.

use gb_core::GameBoy;
use std::time::Instant;

fn main() {
    // Load a simple test ROM (you can replace with any ROM)
    let mut gb = GameBoy::new();

    // Create a minimal ROM that just loops
    let rom = create_loop_rom();
    gb.load_rom(&rom).expect("Failed to load ROM");

    println!("=== GameBoy Headless Performance Benchmark ===\n");
    println!("Running emulator at maximum speed (no rendering, no frame limiting)...\n");

    // Benchmark parameters
    let target_frames = 10_000;
    let cycles_per_frame = 70_224; // GameBoy runs at ~70,224 cycles per frame (59.73 Hz)

    let start_time = Instant::now();
    let mut total_cycles = 0u64;

    // Run for target_frames frames
    for _ in 0..target_frames {
        gb.step_cycles(cycles_per_frame);
        total_cycles += cycles_per_frame as u64;
    }

    let elapsed = start_time.elapsed();
    let elapsed_secs = elapsed.as_secs_f64();

    // Calculate performance metrics
    let frames_per_second = target_frames as f64 / elapsed_secs;
    let speedup = frames_per_second / 59.73; // GameBoy normally runs at 59.73 FPS
    let cpu_mhz = (total_cycles as f64 / elapsed_secs) / 1_000_000.0;

    println!("Results:");
    println!("  Frames executed:     {}", target_frames);
    println!("  Time elapsed:        {:.3}s", elapsed_secs);
    println!("  Frames per second:   {:.0} FPS", frames_per_second);
    println!("  Speedup vs real GB:  {:.0}x faster", speedup);
    println!("  Effective CPU speed: {:.2} MHz (real GB: 4.19 MHz)", cpu_mhz);
    println!();

    // Calculate how long it would take to run 1 million frames
    let time_for_1m = 1_000_000.0 / frames_per_second;
    println!("Extrapolated performance:");
    println!("  1 million frames would take: {:.1}s", time_for_1m);
    println!("  That's {:.0} hours of gameplay in {:.1} seconds!",
        1_000_000.0 / 59.73 / 3600.0,
        time_for_1m
    );
    println!();

    println!("Conclusion:");
    println!("  ✅ This headless emulator can run at {:.0}x real-time speed!", speedup);
    println!("  ✅ Perfect for AI/ML training where you need millions of frames");
    println!("  ✅ No GUI = maximum performance");
}

/// Create a minimal ROM that just loops
fn create_loop_rom() -> Vec<u8> {
    let mut rom = vec![0; 0x8000]; // 32KB

    // Entry point at 0x0100
    rom[0x0100] = 0xC3; // JP 0x0150
    rom[0x0101] = 0x50;
    rom[0x0102] = 0x01;

    // Set required header fields
    rom[0x0147] = 0x00; // ROM only (no MBC)
    rom[0x0148] = 0x00; // 32KB ROM
    rom[0x0149] = 0x00; // No RAM

    // Game code at 0x0150: Infinite loop with some instructions
    let mut pc = 0x0150;

    // XOR A (clear A)
    rom[pc] = 0xAF;
    pc += 1;

    // LD B, 100 (loop counter)
    rom[pc] = 0x06;
    rom[pc + 1] = 100;
    pc += 2;

    // Loop: INC A
    rom[pc] = 0x3C;
    pc += 1;

    // DEC B
    rom[pc] = 0x05;
    pc += 1;

    // JR NZ, -4 (jump back to INC A if B != 0)
    rom[pc] = 0x20;
    rom[pc + 1] = 0xFC; // -4 as i8
    pc += 2;

    // JP 0x0150 (restart)
    rom[pc] = 0xC3;
    rom[pc + 1] = 0x50;
    rom[pc + 2] = 0x01;

    rom
}
