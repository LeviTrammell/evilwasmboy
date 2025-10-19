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

        // DOM elements
        this.statusEl = document.getElementById('status');
        this.fpsEl = document.getElementById('fps');
        this.romInput = document.getElementById('rom-input');
        this.resetBtn = document.getElementById('reset-btn');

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

            // Read ROM file
            const arrayBuffer = await file.arrayBuffer();
            const romData = new Uint8Array(arrayBuffer);

            // Create GameBoy instance if not exists
            if (!this.gameboy) {
                this.gameboy = new this.wasm.WasmGameBoy();
            }

            // Load ROM
            this.gameboy.load_rom(romData);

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
}

// Start the application when DOM is ready
if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', () => {
        window.emulatorApp = new EmulatorApp();
    });
} else {
    window.emulatorApp = new EmulatorApp();
}
