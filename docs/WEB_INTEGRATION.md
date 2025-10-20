# Battery RAM Web Integration

This document describes the battery RAM integration in the EvilWasmBoy web application.

## Overview

The web application (`/web/`) now fully supports battery-backed RAM persistence using browser LocalStorage. Save data is automatically preserved between sessions without any user intervention required.

## Features

### Automatic Save/Load

When a ROM with battery RAM is loaded:
1. **Auto-detection** - The emulator automatically detects battery-backed cartridges
2. **Auto-load** - Save data is loaded from LocalStorage on ROM load
3. **Auto-save** - Saves every second (60 frames) during gameplay
4. **Visual feedback** - Battery status displays save/load information

### Manual Controls

Users can also manually manage save data:

- **💾 Save** - Manually save to LocalStorage
- **📂 Load** - Reload save data from LocalStorage
- **📥 Export .sav** - Download save file to disk (compatible with other emulators)
- **🗑️ Clear** - Delete save data from LocalStorage (with confirmation)
- **Auto-save checkbox** - Enable/disable automatic saving

## Implementation Details

### Files Modified

**`web/emulator.js`** - Added battery RAM functionality:
- `saveBatteryRam(silent)` - Save to LocalStorage
- `loadBatteryRam(silent)` - Load from LocalStorage
- `clearBatteryRam()` - Clear save data
- `exportSaveFile()` - Export .sav file
- Auto-save logic in game loop
- Battery status management

**`web/index.html`** - Added UI controls:
- Battery status display
- Save/load/export/clear buttons
- Auto-save checkbox
- About section updated with battery RAM info

**`web/style.css`** - Added styles:
- `.battery-section` - Container for save controls
- `.battery-controls` - Grid layout for buttons
- `.btn-save` - Green save button style
- `.btn-danger` - Red clear button style
- `.battery-status` - Status message display

### LocalStorage Key Format

```javascript
const saveKey = `gb_save_${romName}`;
```

Example: `gb_save_MyGame` for a ROM file named "MyGame.gb"

### Data Storage Format

Save data is stored as base64-encoded strings:

```javascript
// Save
const ramData = gameboy.save_battery_ram();
const base64 = btoa(String.fromCharCode(...ramData));
localStorage.setItem(saveKey, base64);

// Load
const base64 = localStorage.getItem(saveKey);
const bytes = Uint8Array.from(atob(base64), c => c.charCodeAt(0));
gameboy.load_battery_ram(bytes);
```

## User Experience

### Loading a Battery-Backed ROM

1. User selects ROM file
2. Emulator loads ROM
3. Battery detection runs automatically
4. If battery detected:
   - Save controls are enabled
   - Existing save data is loaded (if present)
   - Status shows "Save data loaded" or "No save data found"
5. If no battery:
   - Save controls remain disabled
   - Status shows "No battery RAM"

### During Gameplay

- Auto-save runs every 60 frames (~1 second)
- Silent auto-save (no status messages to avoid distraction)
- User can manually save at any time
- Progress is continuously preserved

### Exporting Save Files

Users can export saves to `.sav` files for:
- Backup purposes
- Transferring to other emulators
- Sharing with friends

The exported files are raw RAM dumps compatible with most GameBoy emulators.

## Browser Compatibility

### LocalStorage Limits

- **Chrome/Edge**: ~10MB per domain
- **Firefox**: ~10MB per domain
- **Safari**: ~5MB per domain

GameBoy save files are typically 8-32KB, so storage limits are not a concern.

### Supported Browsers

- ✅ Chrome/Edge 90+
- ✅ Firefox 88+
- ✅ Safari 14+
- ✅ Opera 76+

All modern browsers with WebAssembly support are compatible.

## Testing

### Manual Testing Checklist

1. **Load ROM without battery**
   - [ ] Save controls remain disabled
   - [ ] Status shows "No battery RAM"

2. **Load ROM with battery (first time)**
   - [ ] Save controls are enabled
   - [ ] Status shows "No save data found - starting fresh"
   - [ ] Play for a few seconds
   - [ ] Click "Save" button
   - [ ] Status confirms save

3. **Reload same ROM**
   - [ ] Status shows "Save data loaded from LocalStorage"
   - [ ] Game state is restored (verify by checking in-game progress)

4. **Auto-save**
   - [ ] Play for ~2 seconds
   - [ ] Check LocalStorage (DevTools → Application → LocalStorage)
   - [ ] Verify save key exists with base64 data

5. **Export save file**
   - [ ] Click "Export .sav"
   - [ ] Download should start
   - [ ] File name matches ROM name: `RomName.sav`

6. **Clear save data**
   - [ ] Click "Clear"
   - [ ] Confirmation dialog appears
   - [ ] Confirm deletion
   - [ ] Status shows "Save data cleared"
   - [ ] LocalStorage entry is removed

7. **Disable auto-save**
   - [ ] Uncheck "Auto-save" checkbox
   - [ ] Play for several seconds
   - [ ] LocalStorage should not update
   - [ ] Re-enable and verify auto-save resumes

### RAM Size Support

Cartridges with various RAM configurations are supported:

- ✅ **8KB RAM** (0x2000 bytes) - 1 bank
- ✅ **32KB RAM** (0x8000 bytes) - 4 banks
- ✅ **64KB RAM** (0x10000 bytes) - 8 banks
- ✅ **128KB RAM** (0x20000 bytes) - 16 banks

## Troubleshooting

### Save data not persisting

**Possible causes:**
1. Browser in incognito/private mode (LocalStorage disabled)
2. Browser storage quota exceeded (unlikely with GB saves)
3. Browser security settings blocking LocalStorage
4. Auto-save disabled

**Solutions:**
- Use normal browsing mode
- Check browser storage settings
- Manually save using "Save" button

### Export file is empty or corrupted

**Possible causes:**
1. Save data not yet written
2. Browser blocking download

**Solutions:**
- Manually save first before exporting
- Check browser download permissions

### ROM doesn't load previous save

**Possible causes:**
1. ROM file name changed
2. LocalStorage cleared
3. Different browser/device

**Solutions:**
- Use same ROM file name
- Export saves regularly as backup
- Import .sav file if available

## Future Enhancements

Potential improvements:

- [ ] Import .sav file support
- [ ] Multiple save slots per game
- [ ] Cloud sync integration
- [ ] Compressed save storage
- [ ] Save state preview/thumbnails
- [ ] RTC (Real-Time Clock) support for MBC3 cartridges
- [ ] Save file management UI (view all saves, delete old saves)

## Security Considerations

### LocalStorage Safety

- LocalStorage data is **origin-scoped** (same-origin policy)
- Other websites cannot access this emulator's save data
- Save data is **not encrypted** (standard for browser storage)
- Users should not store sensitive data in game saves

### Data Privacy

- All save data stays in the browser (no network requests)
- No telemetry or analytics on save operations
- User can clear data at any time via browser settings or Clear button

## API Reference

### EmulatorApp Methods

```javascript
// Check if current ROM has battery
this.hasBattery // boolean

// Save to LocalStorage
this.saveBatteryRam(silent = false)
// Returns: true if saved, false otherwise

// Load from LocalStorage
this.loadBatteryRam(silent = false)
// Returns: true if loaded, false otherwise

// Clear LocalStorage
this.clearBatteryRam()
// Shows confirmation dialog

// Export .sav file
this.exportSaveFile()
// Downloads file to user's computer

// Get storage key for current ROM
this.getSaveKey()
// Returns: "gb_save_RomName"
```

### Auto-Save Configuration

```javascript
// Enable/disable auto-save
this.autoSaveEnabled = true/false;

// Set auto-save interval (in frames)
this.autoSaveInterval = 60; // Default: 60 frames (~1 second)
```

## Summary

The battery RAM web integration provides a seamless save/load experience for GameBoy games with battery-backed RAM. Users can play Pokemon, Zelda, and other games with persistent save data, just like on real hardware!
