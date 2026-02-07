import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import path from 'path';

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src')
    }
  },
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: './src/test/setup.js',
    coverage: {
        provider: 'v8',
        reporter: ['text', 'html'],
        include: ['src/components/**/*.{js,jsx}'], //  ne couvre QUE les composants
        exclude: [
            'node_modules/',
            'src/test/',
            '**/*.test.js',
            '**/*.test.jsx',
            '**/*.config.js',
            '.next/',
            'out/',           
        ]
        }

    }
});