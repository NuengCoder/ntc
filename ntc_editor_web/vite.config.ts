import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

export default defineConfig({
  plugins: [react()],
  build: {
    // Win7/8/8.1 machines are pointed at `serve editor`; keep the bundle
    // within browsers that still run there (Chrome 109 / Firefox 115 ESR).
    target: ['es2020', 'chrome87', 'firefox78', 'edge88', 'safari14'],
    chunkSizeWarningLimit: 4096,
  },
  worker: {
    format: 'es',
  },
})
