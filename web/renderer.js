/**
 * Renderer - Handles canvas rendering of GameBoy frame buffer
 */
export class Renderer {
    constructor(canvasId) {
        this.canvas = document.getElementById(canvasId);
        if (!this.canvas) {
            throw new Error(`Canvas element '${canvasId}' not found`);
        }

        this.ctx = this.canvas.getContext('2d');
        if (!this.ctx) {
            throw new Error('Failed to get 2D context');
        }

        // GameBoy screen is 160x144 pixels
        this.width = 160;
        this.height = 144;

        // Create ImageData for efficient pixel manipulation
        this.imageData = this.ctx.createImageData(this.width, this.height);

        // Disable image smoothing for crisp pixel art
        this.ctx.imageSmoothingEnabled = false;
    }

    /**
     * Render frame buffer to canvas
     * @param {Uint8Array} frameBuffer - RGB pixel data (160×144×3 bytes)
     */
    render(frameBuffer) {
        const data = this.imageData.data;

        // Convert RGB to RGBA
        for (let i = 0; i < this.width * this.height; i++) {
            const srcOffset = i * 3;
            const dstOffset = i * 4;

            data[dstOffset] = frameBuffer[srcOffset];         // R
            data[dstOffset + 1] = frameBuffer[srcOffset + 1]; // G
            data[dstOffset + 2] = frameBuffer[srcOffset + 2]; // B
            data[dstOffset + 3] = 255;                        // A (fully opaque)
        }

        // Put image data on canvas
        this.ctx.putImageData(this.imageData, 0, 0);
    }

    /**
     * Clear the canvas
     */
    clear() {
        this.ctx.fillStyle = '#000000';
        this.ctx.fillRect(0, 0, this.width, this.height);
    }

    /**
     * Draw a loading message
     */
    showLoading() {
        this.clear();
        this.ctx.fillStyle = '#9bbc0f';
        this.ctx.font = '12px monospace';
        this.ctx.textAlign = 'center';
        this.ctx.fillText('Loading...', this.width / 2, this.height / 2);
    }

    /**
     * Draw "No ROM" message
     */
    showNoRom() {
        this.clear();
        this.ctx.fillStyle = '#9bbc0f';
        this.ctx.font = '10px monospace';
        this.ctx.textAlign = 'center';
        this.ctx.fillText('Load a ROM to start', this.width / 2, this.height / 2);
    }
}
