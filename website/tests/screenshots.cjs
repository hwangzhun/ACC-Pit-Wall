// Capture the real desktop layout with the website's in-memory data providers.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const { writeFile } = require('node:fs/promises')
const { resolve } = require('node:path')
const { version } = require('../../package.json')

async function capture(browser, origin, lang) {
  const page = await browser.newPage({ viewport: { width: 1340, height: 850 } })
  const errors = []
  page.setDefaultTimeout(10000)
  page.on('pageerror', (e) => errors.push(e.message))
  page.on('response', (r) => {
    if (r.status() >= 400) errors.push(r.url())
  })
  await page.addInitScript((locale) => {
    localStorage.setItem('acc-server-manager.language', locale)
    localStorage.setItem('acc-server-manager.theme', 'light')
  }, lang)
  await page.goto(origin + '/demo/?plan=endurance', {
    waitUntil: 'networkidle',
  })
  const cdp = await page.context().newCDPSession(page)
  const images = {}
  for (const [id, selector] of [
    [2, '.event-form'],
    [5, '.entry-list-form'],
    [6, '.bop-container'],
    [7, '.deploy-form'],
    [8, '.json-preview'],
  ]) {
    await page.locator('.win11-sidebar-item').nth(id).click()
    await page.locator(selector).waitFor()
    if (id === 5) {
      for (const button of await page.locator('.win11-driver-expand-btn').all())
        await button.click()
    }
    if (id === 7) {
      await page
        .getByRole('button', {
          name: lang === 'zh' ? '连接' : 'Connect',
          exact: true,
        })
        .click()
      await page.locator('.metrics').waitFor()
    }
    if (id === 8)
      await page
        .locator('.file-list button')
        .filter({ hasText: 'event.json' })
        .click()
    await page.mouse.move(0, 0)
    await page.evaluate(async () => {
      document.activeElement.blur()
      document.querySelector('.win11-content').scrollTop = 0
      await document.fonts.ready
      await Promise.all([...document.images].map((img) => img.decode()))
      await Promise.all(
        document
          .getAnimations()
          .filter((a) => a.effect.getTiming().iterations !== Infinity)
          .map((a) => a.finished.catch(() => {})),
      )
    })
    assert.equal(
      await page.locator('.win11-footer .font-mono').innerText(),
      'v' + version,
    )
    assert.equal(
      await page.locator('html.light').getAttribute('lang'),
      lang === 'zh' ? 'zh-CN' : 'en',
    )
    assert.equal(await page.locator('.win11-sidebar-item .ml-auto').count(), 0)
    assert.deepEqual(errors, [])
    const { data } = await cdp.send('Page.captureScreenshot', {
      format: 'webp',
      quality: 94,
    })
    images[lang + id + '.webp'] = Buffer.from(data, 'base64')
  }
  await page.close()
  return images
}

;(async () => {
  const { createServer } = await import('vite')
  const root = resolve(__dirname, '..')
  const server = await createServer({
    root,
    server: { host: '127.0.0.1', port: 0, hmr: false },
    plugins: [
      {
        name: 'desktop-screenshot-entry',
        enforce: 'pre',
        load(id) {
          if (id !== resolve(root, 'demo/main.js')) return
          return `
          import { createApp } from 'vue'
          import 'flag-icons/css/flag-icons.min.css'
          import Home from '../../src/views/Home.vue'
          import '../../src/style.css'
          import { example } from './samples'
          createApp(Home, { initialConfigs: example() }).mount('#app')
        `
        },
      },
    ],
  })
  try {
    await server.listen()
    const browser = await chromium.launch({
      executablePath: process.env.PITWALL_CHROME,
    })
    try {
      const origin = 'http://127.0.0.1:' + server.httpServer.address().port
      const images = {
        ...(await capture(browser, origin, 'zh')),
        ...(await capture(browser, origin, 'en')),
      }
      for (const [name, data] of Object.entries(images)) {
        await writeFile(resolve(root, 'public', name), data)
        console.log(version, name, data.length)
      }
    } finally {
      await browser.close()
    }
  } finally {
    await server.close()
  }
})()
