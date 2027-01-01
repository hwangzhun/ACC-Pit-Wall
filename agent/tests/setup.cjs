// Production Vue bundle with simulated Tauri IPC. No credentials are used.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const browser = await chromium.launch({executablePath:process.env.PITWALL_CHROME || '/usr/bin/google-chrome'})
  try {
    const p = await browser.newPage({viewport:{width:1320,height:875}})
    p.setDefaultTimeout(4500)
    const errors = []
    p.on('pageerror', e => errors.push(e.message))
    await p.addInitScript(() => {
      window.calls = []
      window.approve = false
      window.key = 'SHA256:fixture'
      window.__TAURI_INTERNALS__ = {transformCallback:()=>1,invoke: async (cmd,a) => {
        if (cmd === 'get_preset_list') return []
        if (['get_server_list','get_connection_status','connect','test_connection'].includes(cmd)) calls.push(cmd)
        if (cmd === 'agent_pair') {
          calls.push('pair')
          if (a.host !== 'localhost' || a.port !== 9843 || a.bundle !== 'fake-bundle') throw Error('bad pairing')
          return {connectionType:'agent',id:'device2',host:a.host,port:a.port,certificate:'fixture'}
        }
        if (cmd === 'agent_ssh_identity') { calls.push('key'); return window.key }
        if (cmd === 'plugin:dialog|ask') { calls.push('ask'); window.confirmText = a.message; return window.approve }
        if (cmd === 'agent_bootstrap') {
          calls.push('setup')
          if (a.setup.root !== 'D:\\Race' || a.setup.sshPort !== 2222 || a.setup.port !== 9843 || a.setup.fingerprint !== window.key) throw Error('bad setup')
          a.events.onmessage('install')
          await new Promise(r => setTimeout(r,250))
          return {connectionType:'agent',id:'device',host:'localhost',port:9843,certificate:'fixture'}
        }
        if (cmd === 'agent_request' && a.op === 'watch') {
          calls.push('watch')
          a.events.onmessage({role:'owner',version:2,service:'stopped',agentVersion:'1.1.0',revision:'1',installed:true,jobs:[],results:[]})
          return new Promise(()=>{})
        }
      }}
    })
    const deploy = async()=>p.locator('.win11-sidebar-item').filter({hasText:'部署'}).click()
    await p.goto('http://127.0.0.1:4971')
    await deploy()
    const run = p.getByRole('button',{name:'部署并配对'})
    await run.waitFor()
    assert(await run.isDisabled())
    await p.getByLabel('服务器地址').fill('localhost')
    await p.getByLabel('SSH 端口').fill('9843')
    await p.getByText('与 Agent 端口重复').waitFor()
    await p.getByLabel('SSH 端口').fill('2222')
    await p.getByLabel('ACC Server 目录').fill('D:\\Race')
    const pwd = p.getByLabel('SSH 密码')
    assert.equal(await pwd.inputValue(),'')
    assert.equal(await p.getByLabel('SSH 端口').inputValue(),'2222')
    await pwd.fill('fake-not-saved')
    await p.locator('#agent-port').fill('9876')
    await run.click()
    const approval = p.locator('.confirm-copy')
    await approval.waitFor()
    assert.deepEqual(await p.evaluate(()=>calls),['key'])
    assert.match(await approval.innerText(), /允许所有来源 IP 访问 Agent TCP 端口 9876/)
    await p.keyboard.press('Escape')
    await approval.waitFor({ state:'hidden' })
    await p.locator('#agent-port').fill('9843')
    await pwd.fill('fake-not-saved')
    await run.click()
    await approval.waitFor()
    assert.match(await approval.innerText(), /允许所有来源 IP 访问 Agent TCP 端口 9843/)
    await p.locator('.confirm-accept').click()
    await p.getByText('校验文件并注册 Windows 服务').waitFor()
    await p.getByRole('button',{name:'连接',exact:true}).click()
    await p.getByRole('button',{name:'部署配置'}).waitFor()
    assert.deepEqual(await p.evaluate(()=>calls),['key','key','setup','watch'])
    assert(!await p.evaluate(()=>JSON.stringify(localStorage).includes('fake-not-saved')))
    await p.reload()
    await deploy()
    await p.getByRole('button',{name:'连接',exact:true}).click()
    await p.getByRole('button',{name:'部署配置'}).waitFor()
    assert.deepEqual(await p.evaluate(()=>calls),['watch'])
    await p.getByRole('button',{name:'添加服务器'}).click()
    await p.getByLabel('服务器地址').fill('localhost')
    await p.getByLabel('SSH 端口').fill('9843')
    await p.getByText('与 Agent 端口重复').waitFor()
    await p.getByLabel('SSH 端口').fill('2222')
    await p.getByLabel('ACC Server 目录').fill('D:\\Race')
    await p.evaluate(()=>window.key='SHA256:changed')
    await pwd.fill('fake-not-saved')
    await run.click()
    await p.getByText(/SSH 主机指纹已变化/).waitFor()
    assert.deepEqual(await p.evaluate(()=>calls),['watch','key'])
    await p.getByRole('button',{name:'已有配对码'}).click()
    await p.getByRole('button',{name:'验证并配对'}).waitFor()
    assert.equal(await pwd.count(),0)
    const bundle = p.getByLabel('邀请或一次性配对信息')
    await bundle.fill('PW1|team.example.com|9876|fixture.' + 'x'.repeat(43) + '=')
    assert.equal(await p.locator('#agent-host').inputValue(),'team.example.com')
    assert.equal(await p.locator('#agent-port').inputValue(),'9876')
    await p.locator('#agent-host').fill('localhost')
    await p.locator('#agent-port').fill('9843')
    await bundle.fill('fake-bundle')
    await p.getByRole('button',{name:'验证并配对'}).click()
    await p.getByRole('button',{name:'连接',exact:true}).click()
    await p.getByRole('button',{name:'部署配置'}).waitFor()
    assert.deepEqual(await p.evaluate(()=>calls),['watch','key','pair','watch'])
    assert(!await p.evaluate(()=>JSON.stringify(localStorage).includes('fake-bundle')))
    assert.deepEqual(errors,[])
    console.log('PASS first setup, port validation, cancel, progress, Agent switch, reload, no saved password, host key change, manual pairing')
  } finally { await browser.close() }
})()
