// Point Playwright at a production build, served from a loopback URL.
const { chromium, webkit } = require('playwright')
const assert = require('node:assert/strict')
const origin = process.env.DEMO_URL || 'http://127.0.0.1:4688'
async function verify(browser, width, en) {
  const page = await browser.newPage({
    viewport: { width, height: 820 },
    hasTouch: width < 900,
    reducedMotion: 'reduce',
  })
  const failures = []
  page.setDefaultTimeout(4000)
  page.on('pageerror', (error) => failures.push(error.message))
  page.on('response', (res) => {
    if (res.status() >= 400) failures.push(res.url())
  })
  await page.route('**/*', (route) => {
    const url = route.request().url()
    if (new URL(url).origin === origin) return route.continue()
    failures.push(url)
    return route.abort()
  })
  const el = (css) => page.locator(css)
  const button = (name) => page.getByRole('button', { name, exact: true })
  const go = async (i) => {
    if (width <= 900) await el('.demo-menu').click()
    await el('.win11-sidebar-item').nth(i).click()
    await el(
      '.win11-content .config-workspace:not(.fade-leave-active), .deploy-form:visible',
    )
      .first()
      .waitFor()
  }
  const prefix = en ? '/en' : ''
  const demo = origin + prefix + '/demo/'
  try {
    await page.goto(origin + prefix + '/')
    await el('.plans button').last().click()
    await el('.edit-plan').click()
    await el('.demo-tip').waitFor()
    assert.equal(page.url(), demo + '?plan=endurance')
    const isLight = () =>
      page.evaluate(() => document.documentElement.classList.contains('light'))
    assert(await isLight())
    const theme = el('.win11-header button').nth(2)
    await theme.click()
    assert.equal(await isLight(), false)
    await page.reload()
    await el('.demo-tip').waitFor()
    assert.equal(await isLight(), false)
    await theme.click()
    assert(await isLight())
    await el('.demo-help').click()
    assert.equal(await el('#duration-2').inputValue(), '180')
    assert.equal(await el('.win11-sidebar-item').count(), 10)
    await el('.demo-next').click()
    await el('.event-rules-form').waitFor()
    assert.equal(page.url(), demo + 'rules/?plan=endurance')
    await page.goBack()
    await el('#ambientTemp').fill('29')
    await el('.event-form .section-heading button').click()
    assert.equal(await el('.session-row').count(), 4)
    assert.match(
      await el('.demo-tip p').last().innerText(),
      /阶段已加|session was added/,
    )
    await go(8)
    await el('.file-list button').filter({ hasText: 'event.json' }).click()
    const json = await el('.editor pre').innerText()
    assert.match(json, /"ambientTemp": 29/)
    assert.match(json, /"track": "spa"/)
    await el('.win11-header button').last().click()
    assert.equal(
      page.url(),
      origin + (en ? '' : '/en') + '/demo/json/?plan=endurance',
    )
    assert.match(await el('.editor pre').innerText(), /"ambientTemp": 29/)
    await el('.win11-header button').last().click()
    if (width <= 900) await el('.demo-menu').click()
    await el('.workspace-actions button').click()
    await el('.save-form input').fill('Test 29')
    assert.match(await el('.demo-note').innerText(), /刷新|Reload/)
    await el('.win11-dialog-footer .primary').click()
    await el('.preset-info strong')
      .filter({ hasText: 'Test 29' })
      .waitFor({ state: 'attached' })
    await go(5)
    await el('.win11-driver-expand-btn').first().click()
    await el('.win11-driver-item').first().click()
    await el('.driver-form').waitFor()
    await el('.win11-dialog-close').last().click()
    await el('.driver-form').waitFor({ state: 'detached' })
    await el('.win11-dialog-close').last().click()
    await go(6)
    await el('.bop-container .config-actions button').last().click()
    await el('.bop-edit-panel').waitFor()
    assert(
      await el('.panel-content').evaluate(
        (e) => e.scrollWidth <= e.clientWidth,
      ),
    )
    await el('.win11-dialog-close').click()
    await el('.bop-edit-panel').waitFor({ state: 'detached' })
    await el('.bop-container .config-actions button').first().click()
    await el('.import-preview').waitFor()
    assert.match(await el('.demo-note').innerText(), /内置样例|sample values/)
    await el('.win11-dialog-close').click()
    await go(7)
    await button(en ? 'Connect' : '连接').click()
    await el('.metrics').waitFor()
    await el('.demo-close').last().click()
    await button(en ? 'Deploy settings' : '部署配置').click()
    assert.match(
      await el('.demo-note').innerText(),
      /模拟服务器|simulated server/,
    )
    await el('.win11-dialog-footer .primary').click()
    await el('.logs')
      .getByText(/config · stopped/)
      .waitFor()
    await button(en ? 'Start' : '启动').click()
    await button(en ? 'Stop' : '停止').waitFor()
    await button(en ? 'Stage settings' : '暂存配置').click()
    await el('.win11-dialog-footer .primary').click()
    await button(en ? 'Restart' : '重启').click()
    await el('.confirm-accept').click()
    await el('.logs')
      .getByText(/restart · running/)
      .waitFor()
    await button(en ? 'Add server' : '添加服务器').click()
    assert(await el('#agent-password').isDisabled())
    await button(en ? 'Back to server' : '返回服务器').click()
    assert.deepEqual(
      await page.evaluate(() =>
        Object.keys(localStorage).filter((k) => k.startsWith('pitwall.')),
      ),
      [],
    )
    await page.reload()
    await el('.demo-tip').waitFor()
    assert.equal(await el('.metrics').count(), 0)
    await el('.demo-tip footer button').first().click()
    for (const i of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) {
      await go(i)
      await el('.demo-tip').waitFor({ state: 'detached' })
      assert.equal(
        await el('.win11-content').evaluate(
          (e) => e.scrollWidth - e.clientWidth,
        ),
        0,
      )
      assert.equal(
        await page.evaluate(
          () => document.documentElement.scrollWidth - innerWidth,
        ),
        0,
      )
    }
    await el('.demo-help').click()
    await el('.demo-tip').waitFor()
    assert.deepEqual(failures, [])
    console.log(browser.browserType().name(), width, en ? 'en' : 'zh', 'passed')
  } catch (error) {
    console.error(
      page.url(),
      failures,
      (await page.innerText('body')).slice(-560),
    )
    throw error
  } finally {
    await page.close()
  }
}
;(async () => {
  for (const type of [chromium, ...(process.env.WEBKIT ? [webkit] : [])]) {
    const browser = await type.launch(
      type === chromium ? { executablePath: process.env.PITWALL_CHROME } : {},
    )
    try {
      await verify(browser, 1366, false)
      await verify(browser, 390, true)
    } finally {
      await browser.close()
    }
  }
})()
