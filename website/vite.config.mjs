import { localizedPages } from './seo.mjs'
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { fileURLToPath } from 'node:url'
import { cp } from 'node:fs/promises'
import { resolve } from 'node:path'
import desktop from '../vite.config.ts'
import tailwind from 'tailwindcss'
import autoprefixer from 'autoprefixer'
import theme from '../tailwind.config.js'
import { sectionAt } from './demo/pages.mjs'

const path = (file) => fileURLToPath(new URL(file, import.meta.url))
const cars = path('../public/car-img')

export default defineConfig({
  base: '/',
  envPrefix: [
    'SITE_URL',
    'UMAMI_WEBSITE_ID',
    'GA4_MEASUREMENT_ID',
    'GTM_CONTAINER_ID',
  ],
  define: { ...desktop.define, __AGENT_PORT__: 42816 },
  resolve: {
    alias: [
      {
        find: /^(?:\.\.\/)+utils\/agentStorage$/,
        replacement: path('./demo/bridge.js'),
      },
      { find: '@tauri-apps/api/core', replacement: path('./demo/bridge.js') },
      { find: '@tauri-apps/api/window', replacement: path('./demo/window.js') },
      {
        find: /^(?:\.\.\/)+services\/lfmApi$/,
        replacement: path('./demo/lfm.js'),
      },
    ],
  },
  build: {
    rollupOptions: { input: [path('./index.html'), path('./demo/index.html')] },
  },
  server: {
    fs: { allow: [path('./'), path('../src'), path('../node_modules'), cars] },
  },
  plugins: [
    vue(),
    localizedPages(),
    {
      name: 'pitwall-demo-assets',
      configureServer(server) {
        server.middlewares.use((req, res, next) => {
          const pathname = req.url.split('?')[0]
          if (sectionAt(pathname)) req.url = '/demo/index.html'
          else if (/^\/car-img\/[\w.-]+\.jpg$/.test(pathname)) {
            req.url = '/@fs/' + cars + pathname.slice(8)
          }
          next()
        })
      },
      async writeBundle({ dir }) {
        await cp(cars, resolve(dir, 'car-img'), { recursive: true })
      },
    },
  ],
  css: {
    postcss: {
      plugins: [
        tailwind({ ...theme, content: [path('../src/') + '**/*.{vue,ts,js}'] }),
        autoprefixer(),
      ],
    },
  },
})
