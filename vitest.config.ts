import { defineConfig } from 'vitest/config'
import react from '@vitejs/plugin-react'

export default defineConfig({
  plugins: [react()],
  test: {
    environment: 'jsdom',
    environmentOptions: {
      // Non-opaque origin so jsdom can expose localStorage / cookies.
      jsdom: { url: 'http://localhost/' }
    },
    globals: true,
    setupFiles: ['./labs/setup.ts'],
    include: ['labs/**/*.test.ts', 'labs/**/*.test.tsx', '**/labs/**/*.test.ts', '**/labs/**/*.test.tsx']
  }
})
