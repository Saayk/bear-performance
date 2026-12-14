import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import { fileURLToPath } from 'node:url'

const page = (file) => fileURLToPath(new URL(`ui/${file}`, import.meta.url))

// The UI lives in ui/; Tauri loads ui/dist in release and the dev server in `npm run dev`.
// Two pages: the app (index.html) and the crosshair overlay window (crosshair.html).
export default defineConfig({
  root: 'ui',
  plugins: [react()],
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { outDir: 'dist', emptyOutDir: true, target: 'es2022', rollupOptions: { input: { main: page('index.html'), crosshair: page('crosshair.html') } } }
})
