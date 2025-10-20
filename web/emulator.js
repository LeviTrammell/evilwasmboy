import { Renderer } from './renderer.js';
import { InputHandler } from './input.js';

/**
 * EmulatorApp - Main application controller
 */
class EmulatorApp {
    constructor() {
        this.wasm = null;
        this.gameboy = null;
        this.renderer = null;
        this.inputHandler = null;
        this.running = false;
        this.animationId = null;

        // FPS tracking
        this.lastFrameTime = 0;
        this.frameCount = 0;
        this.fps = 0;
        this.fpsUpdateTime = 0;

        // Battery RAM tracking
        this.romName = null;
        this.hasBattery = false;
        this.autoSaveEnabled = true;
        this.autoSaveInterval = 60; // Save every 60 frames (~1 second)
        this.autoSaveCounter = 0;

        // DOM elements
        this.statusEl = document.getElementById('status');
        this.fpsEl = document.getElementById('fps');
        this.romInput = document.getElementById('rom-input');
        this.resetBtn = document.getElementById('reset-btn');
        this.batteryStatusEl = document.getElementById('battery-status');
        this.saveBtn = document.getElementById('save-btn');
        this.loadBtn = document.getElementById('load-btn');
        this.clearBtn = document.getElementById('clear-btn');
        this.exportBtn = document.getElementById('export-btn');
        this.autoSaveCheckbox = document.getElementById('auto-save');

        this.init();
    }

    /**
     * Initialize the emulator
     */
    async init() {
        try {
            this.updateStatus('Loading WASM module...');

            // Load WASM module
            this.wasm = await import('../pkg/gb_core.js');
            await this.wasm.default();

            this.updateStatus('WASM loaded successfully');

            // Initialize renderer
            this.renderer = new Renderer('screen');
            this.renderer.showNoRom();

            // Setup event listeners
            this.romInput.addEventListener('change', (e) => this.handleRomLoad(e));
            this.resetBtn.addEventListener('click', () => this.reset());

            // Battery RAM event listeners
            if (this.saveBtn) {
                this.saveBtn.addEventListener('click', () => this.saveBatteryRam());
            }
            if (this.loadBtn) {
                this.loadBtn.addEventListener('click', () => this.loadBatteryRam());
            }
            if (this.clearBtn) {
                this.clearBtn.addEventListener('click', () => this.clearBatteryRam());
            }
            if (this.exportBtn) {
                this.exportBtn.addEventListener('click', () => this.exportSaveFile());
            }
            if (this.autoSaveCheckbox) {
                this.autoSaveCheckbox.addEventListener('change', (e) => {
                    this.autoSaveEnabled = e.target.checked;
                });
            }

            this.updateStatus('Ready - Load a ROM to start');

        } catch (error) {
            console.error('Failed to initialize emulator:', error);
            this.updateStatus(`Error: ${error.message}`);
        }
    }

    /**
     * Handle ROM file selection
     */
    async handleRomLoad(event) {
        const file = event.target.files[0];
        if (!file) return;

        try {
            this.updateStatus(`Loading ${file.name}...`);
            this.renderer.showLoading();

            // Store ROM name (without extension)
            this.romName = file.name.replace(/\.(gb|gbc)$/i, '');

            // Read ROM file
            const arrayBuffer = await file.arrayBuffer();
            const romData = new Uint8Array(arrayBuffer);

            // Create GameBoy instance if not exists
            if (!this.gameboy) {
                this.gameboy = new this.wasm.WasmGameBoy();
            }

            // Load ROM
            this.gameboy.load_rom(romData);

            // Check for battery RAM and auto-load save data
            this.hasBattery = this.gameboy.has_battery();
            if (this.hasBattery) {
                this.enableBatteryControls();
                this.updateBatteryStatus('Cartridge has battery-backed RAM');

                // Automatically load save data if it exists
                const loaded = this.loadBatteryRam(true);
                if (loaded) {
                    this.updateBatteryStatus('Save data loaded from LocalStorage');
                } else {
                    this.updateBatteryStatus('No save data found - starting fresh');
                }
            } else {
                this.disableBatteryControls();
                this.updateBatteryStatus('No battery RAM');
            }

            // Initialize input handler
            if (!this.inputHandler) {
                this.inputHandler = new InputHandler(this);
                this.inputHandler.start();
            }

            // Start emulation
            this.start();

            this.updateStatus(`Running: ${file.name}`);
            this.resetBtn.disabled = false;

        } catch (error) {
            console.error('Failed to load ROM:', error);
            this.updateStatus(`Error loading ROM: ${error.message}`);
            this.renderer.showNoRom();
        }
    }

    /**
     * Start the emulation loop
     */
    start() {
        if (this.running) return;

        this.running = true;
        this.lastFrameTime = performance.now();
        this.fpsUpdateTime = this.lastFrameTime;
        this.frameCount = 0;

        this.gameLoop();
    }

    /**
     * Stop the emulation loop
     */
    stop() {
        if (!this.running) return;

        this.running = false;
        if (this.animationId) {
            cancelAnimationFrame(this.animationId);
            this.animationId = null;
        }

        if (this.inputHandler) {
            this.inputHandler.releaseAll();
        }
    }

    /**
     * Reset the emulator
     */
    reset() {
        if (!this.gameboy) return;

        this.stop();
        this.gameboy.reset();
        this.renderer.clear();
        this.updateStatus('Reset - Click Load ROM to restart');
        this.resetBtn.disabled = true;

        if (this.inputHandler) {
            this.inputHandler.releaseAll();
        }
    }

    /**
     * Main game loop
     */
    gameLoop() {
        if (!this.running) return;

        const currentTime = performance.now();
        const deltaTime = currentTime - this.lastFrameTime;

        // Target: 60 FPS (~16.67ms per frame)
        if (deltaTime >= 16) {
            // Execute one frame (~70224 cycles)
            this.gameboy.step_frame();

            // Get frame buffer and render
            const frameBuffer = this.gameboy.get_frame_buffer();
            this.renderer.render(frameBuffer);

            // Auto-save battery RAM if enabled
            if (this.hasBattery && this.autoSaveEnabled) {
                this.autoSaveCounter++;
                if (this.autoSaveCounter >= this.autoSaveInterval) {
                    this.autoSaveCounter = 0;
                    this.saveBatteryRam(true); // Silent auto-save
                }
            }

            // Update FPS counter
            this.frameCount++;
            if (currentTime - this.fpsUpdateTime >= 1000) {
                this.fps = this.frameCount;
                this.fpsEl.textContent = `FPS: ${this.fps}`;
                this.frameCount = 0;
                this.fpsUpdateTime = currentTime;
            }

            this.lastFrameTime = currentTime;
        }

        // Schedule next frame
        this.animationId = requestAnimationFrame(() => this.gameLoop());
    }

    /**
     * Check if emulator is running
     */
    isRunning() {
        return this.running && this.gameboy !== null;
    }

    /**
     * Press a button
     */
    pressButton(button) {
        if (this.gameboy) {
            this.gameboy.press_button(button);
        }
    }

    /**
     * Release a button
     */
    releaseButton(button) {
        if (this.gameboy) {
            this.gameboy.release_button(button);
        }
    }

    /**
     * Update status message
     */
    updateStatus(message) {
        if (this.statusEl) {
            this.statusEl.textContent = message;
        }
        console.log(`[Emulator] ${message}`);
    }

    /**
     * Update battery status message
     */
    updateBatteryStatus(message) {
        if (this.batteryStatusEl) {
            this.batteryStatusEl.textContent = message;
        }
        console.log(`[Battery] ${message}`);
    }

    /**
     * Enable battery RAM controls
     */
    enableBatteryControls() {
        if (this.saveBtn) this.saveBtn.disabled = false;
        if (this.loadBtn) this.loadBtn.disabled = false;
        if (this.clearBtn) this.clearBtn.disabled = false;
        if (this.exportBtn) this.exportBtn.disabled = false;
    }

    /**
     * Disable battery RAM controls
     */
    disableBatteryControls() {
        if (this.saveBtn) this.saveBtn.disabled = true;
        if (this.loadBtn) this.loadBtn.disabled = true;
        if (this.clearBtn) this.clearBtn.disabled = true;
        if (this.exportBtn) this.exportBtn.disabled = true;
    }

    /**
     * Get LocalStorage key for current ROM
     */
    getSaveKey() {
        return `gb_save_${this.romName}`;
    }

    /**
     * Save battery RAM to LocalStorage
     * @param {boolean} silent - If true, don't show status messages
     */
    saveBatteryRam(silent = false) {
        if (!this.gameboy || !this.hasBattery) return false;

        try {
            const ramData = this.gameboy.save_battery_ram();
            if (ramData) {
                // Convert to base64 for storage
                const base64 = btoa(String.fromCharCode(...ramData));
                const saveKey = this.getSaveKey();
                localStorage.setItem(saveKey, base64);

                if (!silent) {
                    this.updateBatteryStatus(`Saved ${ramData.length} bytes to LocalStorage`);
                }
                return true;
            }
        } catch (error) {
            console.error('Failed to save battery RAM:', error);
            if (!silent) {
                this.updateBatteryStatus(`Error saving: ${error.message}`);
            }
        }
        return false;
    }

    /**
     * Load battery RAM from LocalStorage
     * @param {boolean} silent - If true, don't show status messages
     */
    loadBatteryRam(silent = false) {
        if (!this.gameboy || !this.hasBattery) return false;

        try {
            const saveKey = this.getSaveKey();
            const saveData = localStorage.getItem(saveKey);

            if (saveData) {
                // Convert from base64
                const bytes = Uint8Array.from(atob(saveData), c => c.charCodeAt(0));

                if (this.gameboy.load_battery_ram(bytes)) {
                    if (!silent) {
                        this.updateBatteryStatus(`Loaded ${bytes.length} bytes from LocalStorage`);
                    }
                    return true;
                } else {
                    if (!silent) {
                        this.updateBatteryStatus('Failed to load save data');
                    }
                }
            }
        } catch (error) {
            console.error('Failed to load battery RAM:', error);
            if (!silent) {
                this.updateBatteryStatus(`Error loading: ${error.message}`);
            }
        }
        return false;
    }

    /**
     * Clear battery RAM from LocalStorage
     */
    clearBatteryRam() {
        if (!confirm('Clear save data from LocalStorage? This cannot be undone.')) {
            return;
        }

        try {
            const saveKey = this.getSaveKey();
            localStorage.removeItem(saveKey);
            this.updateBatteryStatus('Save data cleared from LocalStorage');
        } catch (error) {
            console.error('Failed to clear battery RAM:', error);
            this.updateBatteryStatus(`Error clearing: ${error.message}`);
        }
    }

    /**
     * Export save file as .sav
     */
    exportSaveFile() {
        if (!this.gameboy || !this.hasBattery) return;

        try {
            const ramData = this.gameboy.save_battery_ram();
            if (ramData) {
                const blob = new Blob([ramData], { type: 'application/octet-stream' });
                const url = URL.createObjectURL(blob);
                const a = document.createElement('a');
                a.href = url;
                a.download = `${this.romName}.sav`;
                a.click();
                URL.revokeObjectURL(url);

                this.updateBatteryStatus(`Exported save file: ${this.romName}.sav`);
            }
        } catch (error) {
            console.error('Failed to export save file:', error);
            this.updateBatteryStatus(`Error exporting: ${error.message}`);
        }
    }
}

// Start the application when DOM is ready
if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', () => {
        window.emulatorApp = new EmulatorApp();
    });
} else {
    window.emulatorApp = new EmulatorApp();
}
