// Production UI with controlled Agent snapshots and simulated desktop dialogs.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')

;(async () => {
  const browser = await chromium.launch({ executablePath: process.env.PITWALL_CHROME || '/usr/bin/google-chrome' })
  try {
    const page = await browser.newPage({ viewport: { width: 1400, height: 900 } })
    page.setDefaultTimeout(6000)
    const errors = []
    page.on('pageerror', e => errors.push(e.message))
    await page.addInitScript(() => {
      const profiles = ['one', 'two'].map(id => ({
        connectionType: 'agent', id, name: id, host: id + '.example.com', port: 9843, certificate: 'fixture'
      }))
      localStorage.setItem('pitwall.agent.v1', JSON.stringify(profiles))
      localStorage.setItem('pitwall.agent.v1.selected', 'one')
      window.ops = []
      window.__TAURI_INTERNALS__ = {
        transformCallback: () => 1,
        invoke: async (cmd, args) => {
          if (cmd === 'get_preset_list') return []
          if (cmd === 'plugin:dialog|ask') return true
          if (cmd !== 'agent_request') return
          const { op, input, events, profile } = args
          ops.push([profile.id, op])
          if (op === 'watch') {
            const snapshot = {
              invites: true, agentVersion: '1.2.0', version: 2, role: 'owner', rtt: 0, installed: true,
              metrics: { cpu: 0, usedMB: 4096, totalMB: 16384, uptime: 99 },
              revision: 'a', service: 'running', health: { ready: true },
              logs: 'server log tail', jobs: [], results: ['race.json']
            }
            window.update = patch => events.onmessage({ ...Object.assign(snapshot, patch) })
            update({})
            return new Promise(() => {})
          }
          if (op === 'config') {
            if (input.revision !== 'a' || !input.payload.event) throw Error('bad config')
            return [{ action: op, id: input.id, status: 'done', revision: 'a' }]
          }
          if (op === 'invites') return window.invite ? [window.invite] : []
          if (op === 'invite') {
            if (input.action === 'create') {
              if (input.name !== 'Team' || input.ttl !== 0 || input.quota !== 0 || input.role !== 'viewer') throw Error('wrong defaults')
              window.invite = {...input, id:'sample', quota:null, uses:0, active:true}
            }
            if (input.action === 'copy') return {code:'a'.repeat(43)+'='}
            if (input.action === 'pause') Object.assign(window.invite,{paused:true,active:false})
            return {}
          }
          if (op === 'devices') return [{ id: 'one', role: 'owner' }, { id: 'other', role: 'viewer' }]
          if (op === 'audit') return [{ actor:'one', action:'invite.create', subject:'sample', at:1700000000 }]
          if (op === 'result') return input
        }
      }
    })
    await page.goto('http://127.0.0.1:4971')
    const tab = name => page.locator('.win11-sidebar-item').filter({ hasText: name }).click()
    await tab('赛事配置')
    await page.locator('.event-form .config-actions button').click()
    await tab('部署')
    const button = name => page.getByRole('button', { name, exact: true })
    const submit = page.locator('.win11-dialog-footer .primary')
    await button('连接').click()
    await page.getByText('0 ms', { exact: true }).waitFor()
    await button('暂存配置').click()
    await page.getByText(/配置将在下次启动或重启时生效/).waitFor()
    await button('取消').click()
    await page.locator('.win11-dialog').waitFor({ state: 'hidden' })
    assert.deepEqual(await page.evaluate(() => ops), [['one', 'watch']])
    await button('暂存配置').click()
    await submit.click()
    await page.getByText('已完成 · 提交配置').waitFor()
    await page.evaluate(() => update({ service: 'stopped' }))
    await button('部署配置').click()
    await page.evaluate(() => update({ revision: 'b' }))
    await submit.click()
    await page.getByText(/配置已变化，请重新读取/).waitFor()
    assert.deepEqual(await page.evaluate(() => ops), [['one', 'watch'], ['one', 'config']])
    assert.equal(await button('近期任务').count(), 0)
    assert.equal(await button('服务器日志').getAttribute('aria-pressed'), 'true')
    await page.getByText('server log tail').waitFor()
    await button('设备与审计').click()
    await button('撤销').waitFor()
    await page.locator('.device-id summary').last().click()
    await page.locator('.device-id p').last().waitFor()
    await page.locator('.device-actions .win11-select-trigger').click()
    const roleOptions = page.locator('.device-actions .win11-select-option')
    await roleOptions.first().waitFor()
    assert.deepEqual(await roleOptions.allTextContents(), ['数据工程师', '赛车工程师', '赛事总监'])
    await page.getByText(/API 2 · 赛事总监/).waitFor()
    if (process.env.PITWALL_SHOTS) await page.screenshot({path: process.env.PITWALL_SHOTS + '/roles.png'})
    await page.locator('.device-actions .win11-select-trigger').click()
    await page.context().grantPermissions(['clipboard-read','clipboard-write'])
    await button('新建邀请').click()
    const picker = page.locator('.composer .win11-select-trigger').first()
    const inviteRole = page.locator('.composer .win11-select-option')
    assert.equal(await picker.innerText(), '数据工程师')
    await page.locator('.invite-help').getByText(/仅可查看服务器状态和下载成绩/).waitFor()
    await picker.click()
    assert.deepEqual(await inviteRole.allTextContents(), ['数据工程师', '赛车工程师'])
    await inviteRole.last().click()
    await page.locator('.invite-help').getByText(/部署配置及启停/).waitFor()
    await page.locator('#invite-name').fill('Team')
    await button('创建邀请').click()
    await page.locator('.confirm-copy').filter({hasText:'授予赛车工程师权限'}).waitFor()
    await page.keyboard.press('Escape')
    await page.locator('.confirm-copy').waitFor({state:'hidden'})
    await picker.click()
    await inviteRole.first().click()
    await button('创建邀请').click()
    await button('复制邀请').click()
    await page.getByText(/邀请已复制/).waitFor()
    assert.equal(await page.evaluate(()=>navigator.clipboard.readText()), 'PW1|one.example.com|9843|fixture.'+'a'.repeat(43)+'=')
    await button('管理').click()
    await button('暂停').click()
    await button('恢复').waitFor()
    assert.equal(await button('复制邀请').count(), 0)
    await page.locator('.history > summary').click()
    await page.locator('.event summary').click()
    await page.locator('.event code').last().waitFor()
    await button('新建邀请').click()
    for (const width of [1400,1000,760]) {
      await page.setViewportSize({width,height:850})
      assert(await page.locator('.access-block').evaluateAll(rows => rows.every(el => el.scrollWidth <= el.clientWidth + 1)))
    }
    await button('EN').click()
    await page.getByText(/API 2 · Race Director/).waitFor()
    assert.equal(await picker.innerText(), 'Data Engineer')
    await picker.click()
    assert.deepEqual(await inviteRole.allTextContents(), ['Data Engineer', 'Race Engineer'])
    await picker.click()
    await page.locator('.device-actions .win11-select-trigger').click()
    assert.deepEqual(await roleOptions.allTextContents(), ['Data Engineer', 'Race Engineer', 'Race Director'])
    await page.locator('.device-actions .win11-select-trigger').click()
    await button('中文').click()
    await page.setViewportSize({width:1400,height:900})
    await page.evaluate(() => update({ role: 'admin' }))
    await button('设备与审计').waitFor({ state: 'hidden' })
    assert.equal(await button('更新 ACC Server').count(), 0)
    await page.getByText(/API 2 · 赛车工程师/).waitFor()
    await button('启动').waitFor()
    await page.evaluate(() => update({ role: 'viewer', jobs: undefined, logs: undefined }))
    await page.getByText(/API 2 · 数据工程师/).waitFor()
    await button('下载').waitFor()
    assert.equal(await button('启动').count(), 0)
    assert.equal(await button('服务器日志').count(), 0)
    await button('下载').click()
    await page.waitForFunction(() => ops.some(([, op]) => op === 'result'))
    await page.locator('.agent .win11-select-trigger').click()
    await page.locator('.agent .win11-select-option').filter({ hasText: 'two' }).click()
    await button('连接').waitFor()
    assert(!await page.evaluate(() => ops.some(([id]) => id === 'two')))
    await button('连接').click()
    await page.waitForFunction(() => ops.some(([id, op]) => id === 'two' && op === 'watch'))
    await button('EN').click()
    await button('Stage settings').waitFor()
    await page.locator('.win11-header-content button').nth(1).click()
    for (const width of [1400, 1000, 760]) {
      await page.setViewportSize({ width, height: 800 })
      assert(await page.locator('.win11-content').evaluate(el => el.scrollWidth === el.clientWidth))
    }
    assert.deepEqual(errors, [])
    console.log('PASS review, cancel, stage, stale revision guard, logs, owner/admin/viewer, results, profiles, English, narrow windows')
  } finally {
    await browser.close()
  }
})()
