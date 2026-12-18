import { defineConfig } from 'playwright/test';

const baseURL = 'http://127.0.0.1:8321';

export default defineConfig({
    testDir: './tests',
    outputDir: './target/playwright',
    use: {
        baseURL,
        launchOptions: { executablePath: process.env.CHROMIUM_PATH },
        reducedMotion: 'reduce',
        viewport: { width: 390, height: 844 },
    },
    webServer: {
        command: 'cargo run -- serve --host 127.0.0.1 --port 8321',
        url: baseURL,
        timeout: 180_000,
    },
});
