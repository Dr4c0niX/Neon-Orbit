import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import babel from 'vite-plugin-babel';
import path from 'path';

export default defineConfig({
  plugins: [
    babel({
      filter: /\.js$/,
      babelConfig: {
        presets: [['@babel/preset-react', { runtime: 'automatic' }]],
      },
    }),
    react(),
  ],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src')
    }
  },
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: "./src/test/setup.js",
    coverage: {
      provider: "v8",
      reporter: ["text", "html", "json"],
      reportOnFailure: true,
      all: true,
      include: ["src/**/*.{js,jsx}"],
      exclude: [
        'node_modules/',
        'src/test/',
        '**/*.test.js',
        '**/*.test.jsx',
        '**/*.config.js',
        '.next/',
        'out/',
      ],
      extension: [".js", ".jsx"],
    },
  },
});
