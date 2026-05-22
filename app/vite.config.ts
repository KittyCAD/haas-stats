import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'
import { defineConfig } from 'vite'

const devHost = process.env.HAAS_STATS_UI_DEV_HOST ?? '127.0.0.1'
const devPort = Number.parseInt(process.env.HAAS_STATS_UI_DEV_PORT ?? '4174', 10)
const apiOrigin = process.env.HAAS_STATS_API_ORIGIN ?? 'http://127.0.0.1:8080'

export default defineConfig({
  plugins: [react(), tailwindcss()],
  esbuild: { legalComments: 'none' },
  server: {
    host: devHost,
    port: devPort,
    proxy: {
      '/v1': {
        target: apiOrigin,
        changeOrigin: true,
      },
      '/ping': {
        target: apiOrigin,
        changeOrigin: true,
      },
      '/openapi.json': {
        target: apiOrigin,
        changeOrigin: true,
      },
    },
  },
  preview: {
    host: devHost,
    port: devPort,
  },
})
