/**
 * InputHandler - Maps keyboard input to GameBoy buttons
 */
export class InputHandler {
    constructor(emulator) {
        this.emulator = emulator;

        // GameBoy button mappings
        // Matches the button_from_u8 function in wasm.rs:
        // 0=Right, 1=Left, 2=Up, 3=Down, 4=A, 5=B, 6=Select, 7=Start
        this.keyMap = {
            'ArrowRight': 0,  // Right
            'ArrowLeft': 1,   // Left
            'ArrowUp': 2,     // Up
            'ArrowDown': 3,   // Down
            'KeyZ': 4,        // A
            'KeyX': 5,        // B
            'ShiftLeft': 6,   // Select
            'ShiftRight': 6,  // Select
            'Enter': 7,       // Start
        };

        // Track currently pressed keys to prevent repeats
        this.pressedKeys = new Set();

        this.handleKeyDown = this.handleKeyDown.bind(this);
        this.handleKeyUp = this.handleKeyUp.bind(this);
    }

    /**
     * Start listening for keyboard events
     */
    start() {
        window.addEventListener('keydown', this.handleKeyDown);
        window.addEventListener('keyup', this.handleKeyUp);
    }

    /**
     * Stop listening for keyboard events
     */
    stop() {
        window.removeEventListener('keydown', this.handleKeyDown);
        window.removeEventListener('keyup', this.handleKeyUp);
    }

    /**
     * Handle key down events
     */
    handleKeyDown(event) {
        const button = this.keyMap[event.code];

        if (button !== undefined) {
            event.preventDefault();

            // Prevent key repeat
            if (this.pressedKeys.has(event.code)) {
                return;
            }

            this.pressedKeys.add(event.code);

            if (this.emulator && this.emulator.isRunning()) {
                this.emulator.pressButton(button);
            }
        }
    }

    /**
     * Handle key up events
     */
    handleKeyUp(event) {
        const button = this.keyMap[event.code];

        if (button !== undefined) {
            event.preventDefault();
            this.pressedKeys.delete(event.code);

            if (this.emulator && this.emulator.isRunning()) {
                this.emulator.releaseButton(button);
            }
        }
    }

    /**
     * Release all buttons (useful when resetting or pausing)
     */
    releaseAll() {
        if (this.emulator && this.emulator.isRunning()) {
            for (const button of Object.values(this.keyMap)) {
                this.emulator.releaseButton(button);
            }
        }
        this.pressedKeys.clear();
    }
}
