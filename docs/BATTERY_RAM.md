# Battery RAM Persistence

This document explains how to use battery-backed RAM persistence in EvilWasmBoy.

## Overview

GameBoy cartridges with battery-backed RAM can save game progress. The battery provides power to SRAM chips to retain data when the console is powered off.

EvilWasmBoy supports battery RAM persistence for:
- **MBC1 + RAM + Battery** (type 0x03) - Common in early games
- **MBC3 + RAM + Battery** (type 0x13) - Common in mid-era games
- **MBC3 + Timer + Battery** (type 0x0F) - With Real-Time Clock
- **MBC3 + Timer + RAM + Battery** (type 0x10) - With RTC and RAM
- **MBC5 + RAM + Battery** (type 0x1B) - Common in later games

## API Reference

### Rust API

```rust
use gb_core::GameBoy;

let mut gb = GameBoy::new();
gb.load_rom(&rom_bytes)?;

// Check if cartridge has battery RAM
if gb.has_battery() {
    // Get RAM data for saving (returns Option<Vec<u8>>)
    if let Some(save_data) = gb.save_battery_ram() {
        std::fs::write("game.sav", save_data)?;
    }

    // Load RAM data from save file
    let save_data = std::fs::read("game.sav")?;
    gb.load_battery_ram(&save_data);
}
```

### WASM API

```javascript
import init, { WasmGameBoy } from './pkg/gb_core.js';

await init();
const gb = new WasmGameBoy();
await gb.load_rom(romBytes);

// Check if cartridge has battery RAM
if (gb.has_battery()) {
    // Save to LocalStorage
    const ramData = gb.save_battery_ram();
    if (ramData) {
        const base64 = btoa(String.fromCharCode(...ramData));
        localStorage.setItem('game_save', base64);
    }

    // Load from LocalStorage
    const saved = localStorage.getItem('game_save');
    if (saved) {
        const bytes = Uint8Array.from(atob(saved), c => c.charCodeAt(0));
        gb.load_battery_ram(bytes);
    }
}
```

## Storage Strategies

### 1. LocalStorage (Recommended for Web)

**Advantages:**
- Simple API
- Synchronous
- Good browser support
- Sufficient size for GB saves (typically 8-32KB)

**Disadvantages:**
- 5-10MB limit (varies by browser)
- String-based (requires base64 encoding)

```javascript
function saveBatteryRam(gb, romName) {
    const ramData = gb.save_battery_ram();
    if (ramData) {
        const base64 = btoa(String.fromCharCode(...ramData));
        const key = `gb_save_${romName}`;
        localStorage.setItem(key, base64);
        console.log(`Saved ${ramData.length} bytes`);
    }
}

function loadBatteryRam(gb, romName) {
    const key = `gb_save_${romName}`;
    const saved = localStorage.getItem(key);
    if (saved) {
        const bytes = Uint8Array.from(atob(saved), c => c.charCodeAt(0));
        if (gb.load_battery_ram(bytes)) {
            console.log(`Loaded ${bytes.length} bytes`);
            return true;
        }
    }
    return false;
}
```

### 2. IndexedDB (For Large Collections)

**Advantages:**
- Much larger storage limits
- Can store binary data directly
- Structured database

**Disadvantages:**
- More complex API
- Asynchronous

```javascript
async function saveBatteryRamIDB(gb, romName) {
    const ramData = gb.save_battery_ram();
    if (!ramData) return;

    const db = await openDB('gb-saves', 1, {
        upgrade(db) {
            db.createObjectStore('saves');
        }
    });

    await db.put('saves', ramData, romName);
    console.log(`Saved ${ramData.length} bytes to IndexedDB`);
}

async function loadBatteryRamIDB(gb, romName) {
    const db = await openDB('gb-saves', 1);
    const ramData = await db.get('saves', romName);

    if (ramData) {
        gb.load_battery_ram(ramData);
        console.log(`Loaded ${ramData.length} bytes from IndexedDB`);
        return true;
    }
    return false;
}
```

### 3. File System (Native)

For native applications or Electron apps:

```rust
use std::fs;
use std::path::Path;

fn save_to_file(gb: &GameBoy, path: &Path) -> std::io::Result<()> {
    if let Some(ram_data) = gb.save_battery_ram() {
        fs::write(path, ram_data)?;
        println!("Saved to {}", path.display());
    }
    Ok(())
}

fn load_from_file(gb: &mut GameBoy, path: &Path) -> std::io::Result<bool> {
    if path.exists() {
        let ram_data = fs::read(path)?;
        Ok(gb.load_battery_ram(&ram_data))
    } else {
        Ok(false)
    }
}
```

## Best Practices

### When to Save

1. **Periodic auto-save** - Save every 1-2 seconds during gameplay
2. **On V-Blank** - Save after rendering completes
3. **On pause** - Save when user pauses or exits
4. **On write detection** - Only save when RAM has been modified

Example with auto-save:

```javascript
let frameCount = 0;
let autoSaveInterval = 60; // Every 60 frames (~1 second)

function gameLoop() {
    gb.step_frame();
    frameCount++;

    if (frameCount >= autoSaveInterval) {
        frameCount = 0;
        saveBatteryRam(gb, romName);
    }

    requestAnimationFrame(gameLoop);
}
```

### Save File Naming

Use a consistent naming scheme to avoid conflicts:

```javascript
// Option 1: ROM name
const saveKey = `gb_save_${romName}`;

// Option 2: ROM hash (more reliable)
const romHash = await crypto.subtle.digest('SHA-256', romBytes);
const hashHex = Array.from(new Uint8Array(romHash))
    .map(b => b.toString(16).padStart(2, '0'))
    .join('');
const saveKey = `gb_save_${hashHex}`;

// Option 3: Combination
const saveKey = `gb_save_${romName}_${shortHash}`;
```

### Error Handling

Always handle errors gracefully:

```javascript
try {
    const ramData = gb.save_battery_ram();
    if (ramData) {
        localStorage.setItem(saveKey, btoa(String.fromCharCode(...ramData)));
    }
} catch (e) {
    console.error('Failed to save:', e);
    // Fall back to download or show user error
}
```

### Save File Export/Import

Allow users to manually export saves:

```javascript
function exportSave(gb, romName) {
    const ramData = gb.save_battery_ram();
    if (ramData) {
        const blob = new Blob([ramData], { type: 'application/octet-stream' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `${romName}.sav`;
        a.click();
        URL.revokeObjectURL(url);
    }
}

function importSave(gb, file) {
    const reader = new FileReader();
    reader.onload = (e) => {
        const bytes = new Uint8Array(e.target.result);
        gb.load_battery_ram(bytes);
    };
    reader.readAsArrayBuffer(file);
}
```

## RAM Sizes

Different cartridge types use different RAM sizes:

| RAM Size Code | Bytes | Description |
|--------------|-------|-------------|
| 0x00 | 0 | No RAM |
| 0x01 | 2KB | Treated as 8KB |
| 0x02 | 8KB | 1 bank |
| 0x03 | 32KB | 4 banks × 8KB |
| 0x04 | 128KB | 16 banks × 8KB |
| 0x05 | 64KB | 8 banks × 8KB |

Most cartridges use either 8KB (single bank) or 32KB (4 banks) configurations.

## Testing

Run the battery RAM tests:

```bash
cargo test --test test_battery_ram
```

Test coverage includes:
- Battery detection for different MBC types
- Save/load round-trip verification
- RAM banking with multiple banks
- Invalid data handling
- Edge cases (load before ROM, etc.)

## Example Implementation

See `/examples/battery_ram_example.html` for a complete working example with:
- LocalStorage persistence
- Auto-save functionality
- Manual save/load buttons
- Export/import .sav files
- Save data management UI

## Troubleshooting

### Save data not persisting

1. Check if cartridge has battery: `gb.has_battery()`
2. Verify RAM is enabled: Write `0x0A` to `0x0000`
3. Check browser storage quota
4. Verify save key is consistent

### Save file compatibility

Save files from other emulators should work if:
- RAM size matches (8KB, 32KB, etc.)
- File is raw RAM dump (no header)
- Bank order is standard (Bank 0, 1, 2, 3...)

### LocalStorage quota exceeded

- Average GB save: 8-32KB
- LocalStorage limit: 5-10MB
- Can store ~150-600 saves
- Consider IndexedDB for large collections

## Future Enhancements

Potential improvements:
- Compressed saves (gzip)
- Cloud sync (via backend API)
- Save states (full emulator state)
- Multiple save slots per game
- Automatic backup/restore
- Real-Time Clock (RTC) support for MBC3
