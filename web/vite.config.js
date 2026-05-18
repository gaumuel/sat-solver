import { defineConfig } from 'vite'

export default defineConfig({
  server: {
    proxy: {
      '/solve': 'http://127.0.0.1:8080',
      '/hint': 'http://127.0.0.1:8080',
      '/check': 'http://127.0.0.1:8080',
    },
  },
})
