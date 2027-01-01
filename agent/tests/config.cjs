const assert = require('node:assert/strict')
const { chromium } = require('playwright')
;(async () => {
  const b = await chromium.launch({ executablePath: '/usr/bin/google-chrome' })
  try {
    const p = await b.newPage({ viewport: { width: 1300, height: 900 } })
    p.setDefaultTimeout(5500)
    const errors = []
    p.on('pageerror', (e) => errors.push(e.message))
    await p.route('**/*', (route) =>
      route.request().url().startsWith('http://127.0.0.1:4971/') ? route.continue() : route.abort(),
    )
    await p.addInitScript(() => {
      localStorage.setItem('acc-server-manager.theme', 'light')
      localStorage.setItem(
        'pitwall.agent.v1',
        JSON.stringify([
          {
            connectionType: 'agent',
            host: 'test.invalid',
            id: 'a',
            name: 'Demo',
            port: 9843,
            certificate: 'demo',
          },
        ]),
      )
      localStorage.setItem('pitwall.agent.v1.selected', 'a')
      window.__TAURI_INTERNALS__ = {
        invoke: async (cmd, args) => {
          if (cmd === 'get_preset_list') return []
          if (cmd === 'plugin:dialog|ask') return true
          if (cmd === 'agent_request') {
            if (args.op === 'pull')
              return {
                configs: {
                  configuration: {
                    udpPort: 9123,
                    tcpPort: 9124,
                    maxConnections: 42,
                    lanDiscovery: 0,
                    registerToLobby: 0,
                    configVersion: 1,
                  },
                  settings: { serverName: 'New' },
                },
                revision: 'test2',
              }
            if (args.op === 'watch') {
              args.events.onmessage({
                agentVersion: '1.2.1',
                version: 2,
                role: 'owner',
                service: 'stopped',
                results: [],
                installed: true,
                revision: 'test',
                jobs: [],
              })
              return new Promise(() => {})
            }
            if (args.op === 'config') {
              window.received = args.input.payload
              return [{ action: 'config', id: args.input.id, status: 'done', revision: 'test' }]
            }
          }
        },
        transformCallback: () => 1,
      }
    })
    await p.goto('http://127.0.0.1:4971')
    const tab = async (n) => {
      await p.locator('.win11-sidebar-item').nth(n).click()
      await p.waitForTimeout(495)
    }
    const lang = async () => {
      await p.locator('.win11-header-content button').last().click()
      await p.waitForTimeout(100)
    }
    const fill = (id, x) => p.locator('#' + id).fill(String(x))
    const btn = (name) => p.getByRole('button', { name, exact: true })
    const shot = async (name) => {
      if (process.env.PITWALL_SHOTS)
        await p.screenshot({ path: process.env.PITWALL_SHOTS + '/' + name + '.png' })
    }
    const choose = async (ext, content) => {
      const input = p.locator('.win11-dialog input[accept*=".' + ext + '"]')
      await input.setInputFiles({
        name: 'entries.' + ext,
        mimeType: 'text/plain',
        buffer: Buffer.from(content),
      })
      await p.waitForTimeout(350)
    }
    const openImport = () => p.locator('.entry-list-form .config-actions button').first().click()
    await fill('maxCarSlots', 110)
    await fill('safetyRatingRequirement', 100)
    await fill('password', 'fixture')
    await fill('spectatorPassword', 'fixture')
    await tab(1)
    await fill('tcpPort', 9201)
    await fill('udpPort', 9201)
    await fill('maxConnections', -1)
    await tab(2)
    await p.locator('.event-form .config-actions button').last().click()
    await fill('multiplier-0', 28)
    await fill('preRaceWaitingTimeSeconds', 10)
    const fixed = p.locator('.event-form [role=switch]').first()
    await fixed.click()
    const weather = p.locator('.event-form input[type=range]').last()
    assert(await weather.isDisabled())
    assert.equal(await weather.inputValue(), '0')
    await fixed.click()
    assert.equal(await weather.inputValue(), '1')
    await p.locator('.win11-header button').first().click()
    await p.locator('.check-item').first().waitFor()
    await p.waitForTimeout(400)
    assert.match(await p.locator('.win11-dialog').innerText(), /SA/)
    await shot('checks')
    await p.locator('.check-item').first().click()
    await p.waitForTimeout(550)
    await tab(7)
    await btn('连接').click()
    await btn('部署配置').waitFor()
    assert(await btn('部署配置').isDisabled())
    assert(!(await p.evaluate(() => window.received)))
    await tab(5)
    await openImport()
    const header =
      'playerID,teamName,raceNumber,defaultGridPosition,firstName,lastName,shortName,overrideDriverInfo,isServerAdmin,nationality,driverCategory,forcedCarModel,ballastKg,restrictor'
    await choose('csv', header + '\nS76561100000000001,Test,23,1,A,One,ONE,1,0,0,0,宝马 M4 GT3,100,0')
    await shot('import')
    await btn('确认导入').click()
    await p.locator('.win11-driver-expand-btn').click()
    const list = p.locator('.entry-list-form')
    assert.equal(await p.locator('.win11-driver-expand-btn').count(), 1)
    assert.match(await list.innerText(), /宝马 M4 GT3/)
    assert.match(await list.innerText(), /青铜/)
    await lang()
    assert.match(await list.innerText(), /Bronze/)
    assert.equal(await p.locator('html').getAttribute('lang'), 'en')
    await openImport()
    await choose('csv', '23,Test,A,One,S76561100000000001')
    assert.match(await p.locator('.win11-dialog').innerText(), /Column count/)
    await p.locator('.win11-dialog-footer button').last().click()
    assert.match(await list.innerText(), /Test/)
    await lang()
    await openImport()
    await choose(
      'json',
      JSON.stringify({ entries: [1, 2].map((i) => ({ drivers: [{ playerID: 'S7656110000000000' + i }] })) }),
    )
    await p.locator('.win11-dialog input[type=radio]').last().check()
    await btn('确认导入').click()
    await p.waitForTimeout(400)
    assert.equal(await p.locator('.win11-driver-expand-btn').count(), 2)
    await tab(7)
    await btn('读取当前配置').click()
    await p.locator('.confirm-accept').click()
    await p.getByText(/以下文件或字段缺失/).waitFor()
    await p.locator('.confirm-accept').click()
    await tab(0)
    assert.equal(await p.locator('#serverName').inputValue(), 'New')
    assert.equal(await p.locator('#maxCarSlots').inputValue(), '20')
    assert.equal(await p.locator('#password').inputValue(), '')
    await shot('settings')
    await tab(5)
    assert.equal(await p.locator('.win11-driver-expand-btn').count(), 0)
    await tab(6)
    await lang()
    await p.locator('.bop-container .config-actions button').first().click()
    await p.waitForTimeout(400)
    assert.doesNotMatch(await p.locator('.import-dialog-content').innerText(), /\p{Script=Han}/u)
    assert.deepEqual(errors, [])
    console.log(
      'PASS global checks, invalid deployment, weather, CSV retention, driver IDs, JSON import, partial pull and language switch',
    )
  } finally {
    await b.close()
  }
})()
