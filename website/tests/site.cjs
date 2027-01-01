// Run against a production build with Playwright. No traffic leaves the browser.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const path = require('node:path')
const origin = 'https://pitwall.test'
const config = {
  SITE_URL: origin,
  UMAMI_WEBSITE_ID: 'test-site',
  GA4_MEASUREMENT_ID: 'G-TEST',
  GTM_CONTAINER_ID: 'GTM-TEST',
}
;(async () => {
  const b = await chromium.launch({
    executablePath: process.env.PITWALL_CHROME,
  })
  try {
    for (const mode of [
      'both',
      'ga',
      'gtm',
      'umami',
      'invalid',
      'empty',
      'wrong',
      'dnt',
      'gpc',
      'blocked',
      'env',
    ]) {
      if (mode === 'env' && !process.env.TEST_BUILD) continue
      const p = await b.newPage({
        viewport: { width: 390, height: 844 },
        hasTouch: true,
        isMobile: true,
      })
      const ids = { ...config },
        external = [],
        errors = []
      p.on('pageerror', (e) => errors.push(e.message))
      p.setDefaultTimeout(5000)
      if (mode === 'wrong') ids.SITE_URL = 'https://other.test'
      if (mode === 'ga' || mode === 'umami') ids.GTM_CONTAINER_ID = ''
      if (mode === 'gtm' || mode === 'umami') ids.GA4_MEASUREMENT_ID = ''
      if (mode === 'invalid') {
        ids.GA4_MEASUREMENT_ID = 'bad'
        ids.GTM_CONTAINER_ID = 'bad'
        ids.UMAMI_WEBSITE_ID = ''
      }
      await p.addInitScript((m) => {
        if (m === 'dnt')
          Object.defineProperty(navigator, 'doNotTrack', { value: '1' })
        if (m === 'gpc')
          Object.defineProperty(navigator, 'globalPrivacyControl', {
            value: true,
          })
        window.events = []
      }, mode)
      await p.route('**/*', async (r) => {
        const url = new URL(r.request().url())
        if (url.origin === origin) {
          if (
            url.pathname === '/analytics-config.js' &&
            !['empty', 'env'].includes(mode)
          )
            return r.fulfill({
              contentType: 'text/javascript',
              body: 'window.PITWALL_ANALYTICS=' + JSON.stringify(ids),
            })
          return r.fulfill({
            path: path.join(
              mode === 'env'
                ? process.env.TEST_BUILD
                : path.resolve(__dirname, '..', 'dist'),
              url.pathname === '/' ? 'index.html' : url.pathname,
            ),
          })
        }
        external.push(url.pathname)
        if (mode === 'blocked') return r.abort()
        return r.fulfill({
          contentType: 'text/javascript',
          body:
            url.pathname === '/script.js'
              ? 'window.umami={track:(...args)=>events.push(args)}'
              : '',
        })
      })
      await p.goto(origin + '/?lang=zh')
      await p
        .locator('nav .language')
        .evaluate((el) =>
          el.addEventListener('click', (e) => e.preventDefault(), {
            once: true,
          }),
        )
      await p.locator('nav .language').tap()
      await p.locator('.controls button').last().tap()
      await p.locator('.screen').tap()
      await p.locator('dialog button').tap()
      await p.locator('.plans button').last().tap()
      await p.evaluate(() => {
        document.addEventListener('click', (e) => e.preventDefault())
        document.querySelector('.hero .actions a').click()
      })
      const { events, layer } = await p.evaluate(() => ({
        events,
        layer: window.dataLayer || [],
      }))
      const expected = [
        'language-change',
        'feature-select',
        'screenshot-open',
        'schedule-select',
        'download-click',
      ]
      if (['empty', 'wrong', 'dnt', 'gpc', 'invalid'].includes(mode)) {
        assert.deepEqual(external, [])
        assert.deepEqual(layer, [])
      } else {
        const google =
          mode === 'ga' ? ['/gtag/js'] : mode === 'umami' ? [] : ['/gtm.js']
        assert.deepEqual(
          external.sort(),
          [...google, '/script.js', '/recorder.js'].sort(),
        )
        assert.deepEqual(
          await p
            .locator('script[data-website-id]')
            .evaluateAll((els) => els.map((s) => s.dataset.websiteId)),
          ['test-site', 'test-site'],
        )
        if (mode !== 'blocked')
          assert.deepEqual(
            events.map((e) => e[0]),
            expected,
          )
        if (mode === 'ga') {
          assert.equal(layer.filter((v) => v[0] === 'config').length, 1)
          assert.deepEqual(
            layer.filter((v) => v[0] === 'event').map((v) => v[1]),
            expected.map((s) => s.replaceAll('-', '_')),
          )
        } else if (mode !== 'umami') {
          assert.equal(layer.filter((v) => v.event === 'gtm.js').length, 1)
          assert.equal(
            layer.filter((v) => v.ga4_measurement_id === 'G-TEST').length,
            mode === 'gtm' ? 0 : 1,
          )
          assert.deepEqual(
            layer.filter((v) => v.pitwall_params).map((v) => v.event),
            mode === 'blocked'
              ? []
              : expected.map((s) => s.replaceAll('-', '_')),
          )
        }
      }
      if (mode === 'both') {
        const screen = p.locator('.screen')
        await screen.scrollIntoViewIfNeeded()
        await p.waitForTimeout(750)
        const box = await screen.boundingBox(),
          client = await p.context().newCDPSession(p)
        for (const [type, x] of [
          ['touchStart', 300],
          ['touchMove', 220],
          ['touchMove', 130],
          ['touchEnd', 0],
        ]) {
          await client.send('Input.dispatchTouchEvent', {
            type,
            touchPoints: x ? [{ x, y: box.y + 60 }] : [],
          })
        }
        await p.waitForTimeout(350)
        assert.equal(await p.locator('dialog').isVisible(), false)
        assert.match(await p.locator('.screen img').getAttribute('src'), /zh6/)
        assert(
          await p
            .locator('.lap-progress div')
            .evaluate((el) => el.getBoundingClientRect().width > 0),
        )
        await p.emulateMedia({ reducedMotion: 'reduce' })
        assert.equal(await p.locator('.lap-progress').isVisible(), false)
      }
      assert.deepEqual(errors, [])
      console.log(mode, 'passed')
      await p.close()
    }
  } finally {
    await b.close()
  }
})()
