import { resolve } from 'node:path'
import { defineConfig } from 'vite'

export default defineConfig({
  build: {
    rollupOptions: {
      input: {
        index: resolve(import.meta.dirname, 'index.html'),
        basic: resolve(import.meta.dirname, 'basic/index.html'),
        light: resolve(import.meta.dirname, 'light/index.html'),
        texture: resolve(import.meta.dirname, 'texture/index.html'),
      },
    },
  },
})
