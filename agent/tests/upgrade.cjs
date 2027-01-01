// Production UI with simulated Tauri commands. No network credentials.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')

;(async () => {
  const browser = await chromium.launch({ executablePath: process.env.PITWALL_CHROME || '/usr/bin/google-chrome' })
  try {
    const page = await browser.newPage({ viewport: { width: 1200, height: 820 } })
    page.setDefaultTimeout(5000)
    const errors = []
    page.on('pageerror', e => errors.push(e.message))
    await page.addInitScript(() => {
      const profile = { connectionType: 'agent', id: 'original', name: 'ACC Test', host: 'localhost', port: 9843, certificate: 'fixture' }
      localStorage.setItem('pitwall.agent.v1', JSON.stringify([profile]))
      localStorage.setItem('pitwall.agent.v1.selected', profile.id)
      window.pinKey = 'pitwall.ssh.identity.' + JSON.stringify(['localhost',2222])
      localStorage.setItem(pinKey, 'trusted')
      window.ops = []
      window.key = 'changed'
      const snapshot = {
        agentVersion: '1.2.1', version: 2, role: 'owner', rtt: 1, installed: true,
        metrics: { cpu: 0, usedMB: 4096, totalMB: 16384, uptime: 99 },
        revision: 'a', service: 'running', health: { ready: true }, logs: '', jobs: [], results: []
      }
      window.__TAURI_INTERNALS__ = {
        transformCallback: () => 1,
        invoke: async (cmd, args) => {
          if (cmd === 'get_preset_list') return []
          if (!cmd.startsWith('agent_') || cmd === 'agent_disconnect') return
          if (cmd === 'agent_ssh_identity') {
            if (args.host !== profile.host || args.port !== 2222 || args.password) throw Error('identity input')
            ops.push('identity')
            return key
          }
          if (args.profile?.id !== profile.id || args.profile?.certificate !== profile.certificate) throw Error('profile changed')
          if (cmd === 'agent_request' && args.op === 'watch') {
            ops.push('watch')
            window.update = patch => args.events.onmessage({ ...Object.assign(snapshot, patch) })
            update({})
            return new Promise(() => {})
          }
          if (cmd === 'agent_upgrade') {
            const l = args.loginInfo
            if (l.username !== 'Administrator' || l.password !== '  dummy&%  ' || l.sshPort !== 2222 || l.fingerprint !== 'trusted') throw Error('login input')
            ops.push('upgrade')
            args.events.onmessage('backup')
            return new Promise((resolve, reject) => {
              window.progress = args.events.onmessage
              window.finish = success => {
                if (success) { snapshot.agentVersion = '1.3.0'; resolve() }
                else reject('SSH_UPGRADE_RESTORED')
              }
            })
          }
          ops.push(cmd + '.' + args.op)
        }
      }
    })
    await page.goto('http://127.0.0.1:4971')
    await page.locator('.win11-sidebar-item').filter({ hasText: '部署' }).click()
    const button = name => page.getByRole('button', { name, exact: true })
    const upgrade = button('升级 Agent')
    const submit = button('确认升级')
    const password = page.locator('#upgrade-password')
    const dialog = page.locator('.win11-dialog')
    await upgrade.waitFor()
    assert(await upgrade.isDisabled())
    await page.evaluate(() => update({ role: 'viewer', service: 'stopped' }))
    await upgrade.waitFor({ state: 'hidden' })
    await page.evaluate(() => update({ role: 'admin', jobs: [{status:'running',action:'start',id:'x'}] }))
    await upgrade.waitFor()
    assert(await upgrade.isDisabled())
    await page.evaluate(() => update({ jobs: [] }))
    const fill = async () => {
      await upgrade.click()
      await password.waitFor()
      assert.equal(await password.inputValue(), '')
      assert.equal(await page.locator('#upgrade-port').inputValue(),'2222')
      assert(await submit.isDisabled())
      await password.fill('  dummy&%  ')
    }
    await fill()
    if (process.env.UPGRADE_PREVIEW) await page.screenshot({ path: process.env.UPGRADE_PREVIEW, animations: 'disabled' })
    await button('取消').click()
    await dialog.waitFor({state:'hidden'})
    await fill()
    await submit.click()
    await page.getByText(/SSH 主机指纹已变化/).waitFor()
    assert.deepEqual(await page.evaluate(() => ops), ['watch','identity'])
    await page.evaluate(() => { window.key = 'trusted' })
    for (const success of [false,true]) {
      await dialog.waitFor({state:'hidden'})
      await fill()
      await submit.click()
      await dialog.getByText('校验安装并备份旧版').waitFor()
      assert(await button('添加服务器').isDisabled())
      await page.evaluate(() => progress('verify'))
      await dialog.getByText('用原设备验证连接和权限').waitFor()
      if (!success) {
        await page.evaluate(() => progress('rollback'))
        await dialog.getByText('正在恢复原版本').waitFor()
      }
      await page.evaluate(ok => finish(ok),success)
      await page.getByText(success ? /原设备身份和权限已验证/ : /已恢复旧版 Agent/).waitFor()
      await page.getByText(success ? /Agent 1\.3\.0 · API 2 · 管理员/ : /Agent 1\.2\.1 · API 2 · 管理员/).waitFor()
    }
    assert.equal(await upgrade.count(),0)
    assert.deepEqual(await page.evaluate(() => ops), ['watch','identity','identity','upgrade','watch','identity','upgrade','watch'])
    assert(await page.evaluate(() => localStorage.getItem(pinKey) === 'trusted' &&
      localStorage.getItem('pitwall.agent.v1.selected') === 'original' && !JSON.stringify(localStorage).includes('dummy')))
    assert.deepEqual(errors, [])
    console.log('PASS upgrade eligibility, cancel, host key gate, progress, rollback, original device reconnect and permissions')
  } finally {
    await browser.close()
  }
})()
