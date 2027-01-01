const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.PITWALL_CHROME || '/usr/bin/google-chrome',
  })
  try {
    const p = await browser.newPage({ viewport: { width: 1340, height: 850 } })
    p.setDefaultTimeout(4500)
    const errors = []
    p.on('pageerror', (e) => errors.push(e.message))
    await p.addInitScript(() => {
      const key = 'pitwall.agent.v1'
      localStorage.setItem(
        key,
        JSON.stringify([
          {
            id: 'demo',
            connectionType: 'agent',
            host: 'demo.example.com',
            port: 9843,
            name: 'Shanghai GT',
            certificate: 'fixture',
          },
        ]),
      )
      localStorage.setItem(key + '.selected', 'demo')
      localStorage.setItem('acc-server-manager.theme', 'light')
      window.calls = []
      window.keys = []
      window.server = {
        role: 'owner',
        agentVersion: '1.2.0',
        version: 2,
        service: 'running',
        revision: 'abc',
        installed: true,
        jobs: [],
        results: [],
        health: { ready: true },
      }
      window.__TAURI_INTERNALS__ = {
        transformCallback: () => 1,
        invoke: async (cmd, a) => {
          if (cmd === 'get_preset_list') return []
          if (cmd.includes('ssh') || cmd === 'agent_bootstrap') calls.push(cmd)
          if (cmd === 'agent_ssh_keys') return keys
          if (cmd === 'agent_ssh_identity') {
            if (a.host !== 'demo.example.com' || a.port !== 2222) throw Error('wrong SSH endpoint')
            return 'SHA256:fixture'
          }
          if (cmd.startsWith('plugin:dialog')) throw Error('native confirmation')
          if (cmd !== 'agent_request') return
          if (a.op === 'watch') {
            window.update = (patch) => a.events.onmessage({ ...Object.assign(server, patch) })
            update({})
            return new Promise(() => {})
          }
          calls.push(a.op)
          if (a.op === 'migrate') {
            if (
              a.input.from !== '1.2.1' ||
              a.input.sshPort !== 2222 ||
              a.input.fingerprint !== 'SHA256:fixture' ||
              'password' in a.input ||
              Object.keys(a.input.auth).length !== 1 ||
              a.input.auth.key !== keys[1] ||
              a.input.username !== 'Administrator'
            )
              throw Error('wrong migration')
            a.events.onmessage('install')
            server.selfUpdate = true
            server.agentVersion = '1.2.2'
            return server.agentVersion
          }
          if (a.op === 'upgrade') {
            if (a.input.from !== '1.2.0' || Object.keys(a.input).length !== 1) throw Error('wrong target')
            a.events.onmessage('upload')
            server.agentVersion = '1.2.2'
            return server.agentVersion
          }
        },
      }
    })
    await p.goto('http://127.0.0.1:4971')
    const btn = (name) => p.getByRole('button', { name, exact: true })
    const tab = async (i) => {
      await p.locator('.win11-sidebar-item').nth(i).click()
      await p.waitForTimeout(360)
    }
    const shot = async (n) => {
      await p.waitForTimeout(300)
      if (process.env.PITWALL_SHOTS)
        await p.screenshot({ path: process.env.PITWALL_SHOTS + '/' + n + '.png' })
    }
    const dialog = p.getByRole('dialog')
    const upgrade = btn('升级 Agent')
    await tab(0)
    await p.getByText('赛道最大车位 60', { exact: true }).waitFor()
    await p.locator('#maxCarSlots').fill('110')
    await tab(2)
    for (let i = 0; i < 3; i++) await p.locator('.event-form .config-actions button').last().click()
    for (const [i, duration] of [20, 15, 60].entries()) {
      const row = p.locator('.session-row').nth(i)
      if (i) {
        await row.locator('.win11-select-trigger').first().click()
        await p.locator('.win11-select-option:visible').nth(i).click()
      }
      await p.locator('#duration-' + i).fill(String(duration))
    }
    await tab(3)
    await p.locator('#stops').fill('1')
    await p.locator('#driverStintTimeSec').fill('10')
    await p.locator('#maxTotalDrivingTime').fill('65')
    assert.equal(await p.locator('.rule-warning').count(), 0)
    await tab(7)
    assert.equal(await upgrade.count(), 0)
    await btn('连接').click()
    await upgrade.waitFor()
    for (const agentVersion of ['1.2.2', '1.2.10', '2.0.0', 'n/a', undefined]) {
      await p.evaluate((agentVersion) => update({ agentVersion }), agentVersion)
      assert.equal(await upgrade.count(), 0)
    }
    await p.evaluate(() => update({ agentVersion: '1.2.0', role: 'viewer' }))
    assert.equal(await upgrade.count(), 0)
    await p.evaluate(() => update({ role: 'owner' }))
    await upgrade.click()
    await p.getByText(/请等待赛事结束/).waitFor()
    await p.keyboard.press('Escape')
    await dialog.waitFor({ state: 'hidden' })
    await btn('停止').click()
    await p.locator('.confirm-accept').waitFor()
    await shot('stop')
    await p.keyboard.press('Escape')
    await dialog.waitFor({ state: 'hidden' })
    await btn('暂存配置').click()
    await p.locator('.review').waitFor()
    await shot('review')
    assert.equal(await p.locator('.review .session').count(), 3)
    assert.match(await dialog.innerText(), /95 分钟/)
    assert.doesNotMatch(await dialog.innerText(), /与前一节重叠|比强制次数多|额外进站/)
    await p.setViewportSize({ width: 780, height: 680 })
    await p.locator('.rules summary').click()
    assert(await p.locator('.review').evaluate((el) => el.scrollWidth <= el.clientWidth))
    await p.setViewportSize({ width: 1340, height: 850 })
    await btn('取消').click()
    await dialog.waitFor({ state: 'hidden' })
    await p.evaluate(() => update({ service: 'stopped' }))
    await btn('部署配置').click()
    await shot('deploy')
    assert.match(await dialog.innerText(), /赛道最大车位 60/)
    assert.doesNotMatch(await dialog.innerText(), /下调至|赛道最大车位 29/)
    await btn('取消').click()
    await dialog.waitFor({ state: 'hidden' })
    await upgrade.click()
    await p.getByText(/未找到可用密钥/).waitFor()
    const password = p.locator('#upgrade-password')
    const review = btn('核对并升级')
    const port = p.locator('#upgrade-port')
    assert.match(await dialog.innerText(), /SSH 升级一次/)
    assert(await review.isDisabled())
    assert.equal(await password.count(), 0)
    await btn('仅本次使用密码').click()
    await password.fill('fixture-only')
    await port.fill('9843')
    assert(await review.isDisabled())
    await port.fill('2222')
    await review.click()
    await p.locator('.confirm-copy').waitFor()
    await p.keyboard.press('Escape')
    await p.locator('.confirm-copy').waitFor({ state: 'hidden' })
    assert.equal(await password.inputValue(), '')
    const key = 'pitwall.ssh.identity.' + JSON.stringify(['demo.example.com', 2222])
    await p.evaluate((key) => localStorage.setItem(key, 'SHA256:wrong'), key)
    await p.evaluate(() => {
      keys = ['SHA256:1234567890123456789012345678901234567890123']
    })
    await btn('使用 SSH 密钥').click()
    await p.locator('.key-choice code').waitFor()
    await shot('migration')
    assert.equal(await password.count(), 0)
    await review.click()
    await p.getByText(/SSH 主机指纹已变化/).waitFor()
    assert.equal(await password.count(), 0)
    assert.deepEqual(await p.evaluate(() => calls), [
      'agent_ssh_keys',
      'agent_ssh_identity',
      'agent_ssh_keys',
      'agent_ssh_identity',
    ])
    await p.keyboard.press('Escape')
    await dialog.waitFor({ state: 'hidden' })
    await p.evaluate((key) => {
      keys.push('SHA256:selected')
      localStorage.removeItem(key)
      update({ agentVersion: '1.2.1' })
    }, key)
    await upgrade.click()
    await p.locator('.key-choice .win11-select-trigger').click()
    assert(await review.isDisabled())
    await p.getByText('SHA256:selected', { exact: true }).click()
    assert.equal(await password.count(), 0)
    await review.click()
    await p.locator('.confirm-copy').waitFor()
    await shot('confirm')
    await btn('开始升级').click()
    await p.getByText(/Agent 已升级至 1.2.2/).waitFor()
    assert.equal(await upgrade.count(), 0)
    assert.deepEqual(await p.evaluate(() => calls.slice(-2)), ['agent_ssh_identity', 'migrate'])
    assert.equal(await p.evaluate((key) => localStorage.getItem(key), key), 'SHA256:fixture')
    assert(!(await p.evaluate(() => JSON.stringify(localStorage).includes('fixture-only'))))
    await p.waitForFunction(() => document.querySelectorAll('[role="dialog"]').length === 0)
    await p.evaluate(() => {
      calls.length = 0
      update({ selfUpdate: true, agentVersion: '1.2.0' })
    })
    await upgrade.click()
    await shot('upgrade')
    assert.equal(await dialog.locator('input').count(), 0)
    assert.doesNotMatch(await dialog.innerText(), /SSH/)
    await p.keyboard.press('Escape')
    await dialog.waitFor({ state: 'hidden' })
    assert.deepEqual(await p.evaluate(() => calls), [])
    await upgrade.click()
    await btn('开始升级').click()
    await p.getByText(/Agent 已升级至 1.2.2/).waitFor()
    assert.deepEqual(await p.evaluate(() => calls), ['upgrade'])
    assert.equal(await upgrade.count(), 0)
    assert.deepEqual(errors, [])
    console.log(
      'PASS key migration, zero/one/multiple keys, host key, cancel, no password in key flow, upgrade without SSH, owner, version and running guards',
    )
  } finally {
    await browser.close()
  }
})()
