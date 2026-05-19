import { defineConfig } from 'vite'

export default defineConfig({
  optimizeDeps: {
    exclude: ['@sat-solver/pkg'],
  },
})
