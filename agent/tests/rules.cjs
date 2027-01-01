// Run against Vite preview on port 4971 with a simulated desktop and Agent.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')

;(async () => {
  const browser = await chromium.launch({ executablePath: process.env.PITWALL_CHROME || '/usr/bin/google-chrome' })
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 960 } })
    page.setDefaultTimeout(5000)
    const errors = []
    page.on('pageerror', e => errors.push(e.message))
    await page.addInitScript(() => {
      localStorage.setItem('acc-server-manager.theme', 'light')
      localStorage.setItem('pitwall.agent.v1', JSON.stringify(['Monza', 'Spa'].map(id => ({
        connectionType: 'agent', id, name: id + ' · GT3', host: id.toLowerCase() + '.example.com', port: 9843, certificate: 'fixture'
      }))))
      localStorage.setItem('pitwall.agent.v1.selected', 'Monza')
      window.__TAURI_INTERNALS__ = {
        transformCallback: () => 1,
        invoke: async (cmd, a) => {
          if (cmd === 'get_preset_list') return [{ name: 'GT3 Endurance' }]
          if (cmd === 'load_preset_cmd') return { name: a.name, configs: {
            settings: { serverName: 'GT3 Endurance' }, configuration: { registerToLobby: 0 },
            event: { track: 'monza', sessionOverTimeSeconds: 120, sessions: ['Q', 'R'].map(sessionType => ({
              sessionType, dayOfWeekend: 2, hourOfDay: 14, timeMultiplier: 4, sessionDurationMinutes: sessionType === 'Q' ? 20 : 180
            })) },
            eventRules: { driverStintTimeSec: 0, maxTotalDrivingTime: 0, qualifyStandingType: 0 },
            entryList: { entries: [] }, assistRules: {}, bop: { entries: [] }
          } }
          if (cmd === 'plugin:dialog|ask') return true
          if (cmd !== 'agent_request') return
          if (a.op === 'watch') {
            a.events.onmessage({ role: 'owner', installed: true, service: 'stopped', version: 2,
              agentVersion: '1.2.0', revision: 'a', results: [], jobs: [] })
            return new Promise(() => {})
          }
          if (a.op === 'config') {
            window.uploaded = a.input.payload.eventRules
            return [{ action: 'config', id: a.input.id, status: 'done', revision: 'a' }]
          }
        }
      }
    })
    const tab = name => page.locator('.win11-sidebar-item').filter({ hasText: name }).click()
    const button = name => page.getByRole('button', { name, exact: true })
    const shot = async name => {
      if (!process.env.PITWALL_SHOTS) return
      await page.waitForTimeout(450)
      await page.screenshot({ path: process.env.PITWALL_SHOTS + '/' + name + '.png' })
    }
    await page.goto('http://127.0.0.1:4971')
    await tab('部署')
    await page.locator('.picker .win11-select-trigger').click()
    assert.equal(await page.locator('.picker .identity-copy strong').count(), 3)
    await shot('servers')
    await page.locator('.picker .win11-select-trigger').click()
    await button('连接').click()
    await button('查看赛事配置').click()
    await page.locator('.event-form').waitFor()
    await tab('部署')
    await button('断开').click()
    await page.locator('.quick-switch .win11-select-trigger').click()
    await page.locator('.quick-switch .win11-select-option').first().click()
    const toast = page.locator('.win11-notify')
    await toast.filter({ hasText: 'GT3 Endurance' }).waitFor()
    assert((await toast.boundingBox()).y > 800)
    await shot('notice')
    await toast.locator('button').click()
    await tab('赛事规则')
    const field = id => page.locator('#' + id)
    assert.equal(await field('driverStintTimeSec').inputValue(), '')
    assert(await field('pit-window').isDisabled())
    await field('stops').fill('1')
    for (const id of ['stops', 'pit-window','maxDriversCount', 'driverStintTimeSec','maxTotalDrivingTime','tyreSetCount']) {
      const before = await field(id).inputValue()
      await field(id).fill('-9')
      assert.equal(await field(id).inputValue(), before)
    }
    await field('pit-window').fill('181')
    await page.getByText(/不能超过最短正赛/).waitFor()
    await field('stops').fill('2')
    assert(await field('pit-window').isDisabled())
    await field('maxDriversCount').fill('3')
    await field('driverStintTimeSec').fill('55')
    await page.getByText(/请同时设置/).waitFor()
    await button('清除两项驾驶上限').click()
    assert.equal(await field('driverStintTimeSec').inputValue(), '')
    await field('driverStintTimeSec').fill('55')
    await field('maxTotalDrivingTime').fill('58')
    await page.getByText(/满编仅能驾驶 174 分钟/).waitFor()
    await shot('rules-budget')
    await field('maxTotalDrivingTime').fill('')
    await page.getByText(/请同时设置/).waitFor()
    await shot('rules-error')
    await tab('JSON 预览')
    await page.locator('.file-list button').filter({ hasText: 'eventRules.json' }).click()
    assert(await button('复制').isDisabled())
    assert(await button('下载').isDisabled())
    await tab('部署')
    await button('连接').click()
    await button('部署配置').waitFor()
    assert(await button('部署配置').isDisabled())
    assert(!await page.evaluate(() => window.uploaded))
    await button('前往修正').click()
    await field('maxTotalDrivingTime').fill('65')
    assert.equal(await page.getByText(/预计至少驶入维修区/).count(), 0)
    await field('driverStintTimeSec').fill('65')
    await page.locator('.rule-warning').waitFor({ state: 'hidden' })
    await shot('rules')
    await page.setViewportSize({ width: 780, height: 850 })
    await button('EN').click()
    await page.locator('.win11-header-content button').nth(2).click()
    assert(await page.locator('.win11-content').evaluate(el => el.scrollWidth <= el.clientWidth))
    await button('中文').click()
    await page.setViewportSize({ width: 1440, height: 960 })
    await tab('JSON 预览')
    await page.locator('.file-list button').filter({ hasText: 'eventRules.json' }).click()
    const download = page.waitForEvent('download')
    await button('下载').click()
    const json = JSON.parse(require('node:fs').readFileSync(await (await download).path(), 'utf16le').replace(/^\uFEFF/, ''))
    assert.equal(json.driverStintTimeSec, 3900)
    assert.equal(json.maxTotalDrivingTime, 3900)
    assert.equal(json.qualifyStandingType, 1)
    assert.equal(json.pitWindowLengthSec, -1)
    await tab('部署')
    await button('部署配置').click()
    await page.locator('.win11-dialog-footer .primary').click()
    await page.waitForFunction(() => window.uploaded)
    assert.deepEqual(await page.evaluate(() => window.uploaded), json)
    assert.deepEqual(errors, [])
    console.log('PASS server picker, preset toast, numeric fields, race checks, blocked deployment and JSON parity')
  } finally { await browser.close() }
})()
