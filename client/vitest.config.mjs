import { defineConfig } from "vitest/config";
import react from '@vitejs/plugin-react';
import path from 'path';

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: "./tests/setup.js", 
    coverage: {
      provider: "v8",
      reporter: ["text", "html", "json"],
      all: true,
      include: ["src/**/*.{js,jsx}"],
      exclude: [
        'node_modules/',
        'src/test/',
        '/*.test.js',
        '/.test.jsx',
        '**/.config.js',
        '.next/',
        'out/',
      ],
      extension: [".js", ".jsx"],
    },
  },
});