// Test only the WebView part of the frame. Native DWM styling requires Windows.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')

;(async () => {
  const browser = await chromium.launch({ executablePath: process.env.PITWALL_CHROME || '/usr/bin/google-chrome' })
  try {
    for (const [soft, theme, scale] of [[false, 'light', 1], [true, 'light', 1], [true, 'dark', 1.5]]) {
      const page = await browser.newPage({ viewport: { width: 1400, height: 900 }, deviceScaleFactor: scale })
      page.setDefaultTimeout(5000)
      await page.addInitScript(({ soft, theme }) => {
        if (soft) window.__PITWALL_SOFT_FRAME__ = true
        localStorage.setItem('acc-server-manager.theme', theme)
        let maximized = false
        window.__TAURI_INTERNALS__ = {
          metadata: { currentWindow: { label: 'main' } },
          transformCallback: () => 1,
          invoke: async (cmd) => {
            if (cmd === 'get_preset_list') return []
            if (cmd === 'plugin:window|is_maximized') return maximized
            if (cmd === 'plugin:window|maximize') maximized = true
            if (cmd === 'plugin:window|unmaximize') maximized = false
          },
        }
      }, { soft, theme })
      await page.goto('http://127.0.0.1:4971')
      await page.locator('.win11-sidebar-item').last().click()
      const version = 'v' + require('../../package.json').version
      assert.equal(await page.locator('.win11-footer .font-mono').innerText(), version)
      assert.equal(await page.locator('.about-brand dd.font-mono').innerText(), version)
      const frame = page.locator('.win11-app')
      async function verify(inset, state) {
        const { width, height } = page.viewportSize()
        assert.deepEqual(await frame.boundingBox(), { x: inset, y: inset, width: width - 2 * inset, height: height - 2 * inset })
        assert.equal(await page.evaluate(() => document.documentElement.scrollHeight), height)
        if (process.env.PITWALL_SHOTS && soft) {
          await page.screenshot({ path: process.env.PITWALL_SHOTS + '/frame-' + theme + '-' + state + '.png', omitBackground: true, animations: 'disabled' })
        }
      }
      await verify(soft ? 10 : 0, 'normal')
      await page.locator('[title="最大化"]').click()
      await page.locator('.win11-titlebar.is-maximized').waitFor()
      await verify(0, 'maximized')
      await page.locator('[title="还原"]').click()
      await page.locator('.win11-titlebar.is-maximized').waitFor({ state: 'hidden' })
      await page.setViewportSize({ width: 1000, height: 720 })
      await verify(soft ? 10 : 0, 'restored')
      await page.close()
    }
    console.log('PASS native content bounds, soft frame, maximize, restore, resize, light and dark at 100% and 150%')
  } finally {
    await browser.close()
  }
})()
