// Synthetic IPC snapshots only. No fixture is shipped with the desktop app.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const browser = await chromium.launch({ executablePath: process.env.PITWALL_CHROME || '/usr/bin/google-chrome' })
  try {
    const p = await browser.newPage({ viewport: { width: 1400, height: 900 } })
    const errors = []
    p.on('pageerror', (e) => errors.push(e.message))
    p.setDefaultTimeout(5000)
    await p.addInitScript(() => {
      const servers = ['one', 'two'].map((id) => ({
        connectionType: 'agent',
        id,
        name: 'Pitwall Test ' + id,
        host: 'localhost',
        port: 9843,
        certificate: 'fixture'
      }))
      localStorage.setItem('pitwall.agent.v1', JSON.stringify(servers))
      localStorage.setItem('pitwall.agent.v1.selected', 'one')
      const now = Date.now()
      const cars = Array.from({ length: 80 }, (_, i) => ({
        id: i,
        number: i + 1,
        model: [30, 32, 34, 31][i % 4],
        laps: 24,
        last: 138231 + i * 87,
        best: 137634 + i * 87,
        splits: [38521 + i * 87, 62315, 37395],
        bestSplits: [38521 + i * 87, 62315, 36798],
        history: Array.from({ length: 20 }, (_, j) => ({
          number: j + 5,
          time: 138231 + i * 87 + ((j * 271) % 431),
          driver: 0,
          valid: j !== 8,
          splits: [38521, 62315, 37395]
        }))
      }))
      const result = '261231_140000_R.json'
      const final = {
        kind: 'R',
        track: 'spa',
        wet: false,
        cars: cars.map((c, i) => ({
          ...c,
          pos: i + 1,
          team: 'Test Racing ' + (1 + (i % 4)),
          name: 'Test Driver ' + c.number,
          drivers: ['Test Driver ' + c.number],
          driverTimes: [3782000],
          cup: i % 3
        })),
        penalties: [{ id: 2, reason: 'Cutting', type: 'DriveThrough', value: 3, lap: 10, cleared: 12 }]
      }
      const live = {
        epoch: 1,
        source: { sent: now, at: now, state: 'live' },
        capabilities: { log: true, weather: false, laps: true, position: false },
        session: { kind: 'R', track: 'spa', started: now - 2124000, phase: 'active', online: 32 },
        weather: null,
        config: {
          sessions: ['P', 'Q', 'R'].map((kind, i) => ({ kind, minutes: [20, 15, 120][i], multiplier: 1 })),
          name: 'Pitwall · Test session',
          maxCars: 80,
          directory: true,
          dump: 1,
          ambient: 24,
          cloud: 0.5,
          rain: 0.2,
          randomness: 3
        },
        cars: cars.slice(0, 32),
        events: [{ at: now, code: 'fastest', id: 0, time: 137634 }]
      }
      const state = {
        agentVersion: '1.2.0',
        version: 2,
        role: 'viewer',
        results: [result],
        liveTiming: live,
        service: 'running',
        health: { ready: true },
        installed: true
      }
      window.calls = []
      window.__TAURI_INTERNALS__ = {
        transformCallback: () => 1,
        invoke: async (cmd, args) => {
          if (cmd === 'get_preset_list') return []
          if (cmd !== 'agent_request') return
          const { profile, events, op } = args
          calls.push([profile.id, op])
          if (op === 'timing') return final
          if (op === 'watch') {
            window.update = (patch) =>
              events.onmessage(structuredClone({ ...state, serverTime: Date.now(), ...patch }))
            window.count = (n) => update({ liveTiming: { ...live, cars: cars.slice(0, n) } })
            window.drive = (lap) => update({ liveTiming: {
              ...live, session: { ...live.session, kind: 'Q', estimated: true, started: Date.now() - 240000 },
              source: { ...live.source, nativeDelayMs: 240000, splitLog: 'stdout', lapLog: lap ? 'stdout' : null },
              capabilities: { ...live.capabilities, laps: lap },
              cars: [{ ...cars[0], laps: lap ? 1 : 0, last: lap ? 120692 : null, lastSplit: lap ? null : 42320, currentSplits: lap ? [null,null,null] : [38280,42320,null],
                best: null, unflaggedBest: lap ? 120692 : null,
                splits: lap ? [38280,42320,40092] : [null,null,null], bestSplits: [null,null,null],
                history: lap ? [{number:1, time:120692, valid:null, splits:[38280,42320,40092]}] : [] }],
              events: [{ at: now, id: 0, code: lap ? 'lap' : 'join', time: lap ? 120692 : null }]
            } })
            window.finish = () =>
              update({ liveTiming: { ...live, result, session: { ...live.session, phase: 'over' } } })
            window.stale = () => update({ liveTiming: { ...live, source: { ...live.source, state: 'stale' } } })
            window.direct = (weatherState) => update({liveTiming:{
              ...live, epoch: 42, config: {...live.config, diagnosticsPort: 19732},
              source: {...live.source, console: true, state: 'stale', weatherState},
              capabilities: {...live.capabilities, weather: weatherState === 'live'},
              weather: weatherState === 'live' ? {at:Date.now(),ambient:24.29,road:32.43,rain:0.6,cloud:0.9,wetness:null} : null
            }})
            window.condition = (at) =>
              update({
                liveTiming: {
                  ...live,
                  capabilities: { ...live.capabilities, weather: true },
                  weather: { at: now - at, ambient: 23, road: 32, rain: 0.2, cloud: 0.6, wetness: 0.1 }
                }
              })
            if (profile.id === 'one') update({})
            else update({ liveTiming: undefined, agentVersion: '1.1.1' })
            return new Promise(() => {})
          }
        }
      }
    })
    await p.goto('http://127.0.0.1:4971')
    await p.locator('[title="赛事监控"]').click()
    const board = p.locator('.timing')
    const button = (name) => board.getByRole('button', { name, exact: true })
    const waitRows = (n) =>
      p.waitForFunction((n) => document.querySelectorAll('.standings tbody tr').length === n, n)
    await waitRows(32)
    assert.equal(await board.locator('td').first().textContent(), '—')
    assert.match(await board.innerText(), /暂无实况/)
    assert.doesNotMatch(await board.innerText(), /GAP|INT\b/)
    await p.waitForTimeout(450)
    await p.screenshot({ path: '/tmp/pitwall-live.png' })
    await p.evaluate(() => stale())
    await board.getByText('赛事记录已过期').waitFor()
    await p.evaluate(() => direct('live'))
    await board.getByText('专服控制台', {exact:false}).first().waitFor()
    await board.getByText('UDP 19732 · 实时').waitFor()
    assert.match(await board.locator('.readings').innerText(), /32.4°C/)
    await p.evaluate(() => direct('bind'))
    await board.getByText(/绑定失败/).waitFor()
    assert.doesNotMatch(await board.locator('.readings').innerText(), /32.4°C/)
    await p.evaluate(() => direct('stale'))
    await board.getByText('天气已过期').waitFor()
    await p.evaluate(() => condition(11000))
    await p.evaluate(() => condition(0))
    await board.locator('.readings').click()
    await board.locator('.charts svg').first().waitFor()
    assert.equal(await board.locator('.charts svg').count(), 2)
    await board.locator('.readings').click()
    await p.evaluate(() => update({}))
    await board.locator('tbody tr').first().click()
    await button('☆ 关注此车').click()
    await p.keyboard.press('Escape')
    assert.equal(await board.locator('.pins button').count(), 1)
    await board.locator('input').fill('#11')
    await waitRows(1)
    await board.locator('input').fill('')
    for (const n of [20, 40, 60, 80]) {
      await p.evaluate((n) => count(n), n)
      await waitRows(n)
    }
    await p.keyboard.press('F11')
    await button('退出大屏').waitFor()
    await p.evaluate(() => drive(false))
    await waitRows(1)
    await board.getByText('已收到分段，等待完圈').waitFor()
    const row = board.locator('.standings tbody tr').first()
    assert.deepEqual((await row.locator('td').allTextContents()).slice(-3).map(v => v.trim()), ['38.280','42.320','—'])
    assert.equal(await row.getByText('42.320',{exact:true}).count(), 2)
    await p.evaluate(() => drive(true))
    await board.locator('.event-list').getByText(/完成一圈/).waitFor()
    assert.deepEqual((await row.locator('td').allTextContents()).slice(-3).map(v => v.trim()), ['38.280','42.320','40.092'])
    assert.match(await board.locator('.summary').innerText(), /预计已用\s+00:04:0\d/)
    assert.match(await board.locator('.summary').innerText(), /参考最快[^\n]*\s+2:00\.692\s*\?/)
    assert.equal(await board.locator('.summary .purple').count(), 0)
    assert.match(await board.locator('.foot').innerText(), /延迟约 00:04:00/)
    assert.equal((await row.innerText()).match(/2:00\.692/g).length, 2)
    await row.click()
    await board.getByText('参考最快（待核实）').waitFor()
    await p.keyboard.press('Escape')
    assert.match(await board.locator('.foot').innerText(), /ACCServerService.out.log/)
    await p.evaluate(() => count(80))
    for (const [width, height] of [
      [1920, 1080],
      [2560, 1440],
      [3840, 2160]
    ]) {
      await p.setViewportSize({ width, height })
      await p.waitForTimeout(250)
      if (width === 1920) await p.screenshot({ path: '/tmp/pitwall-wall.png' })
      assert.ok(await board.locator('.scroll').evaluate((n) => n.scrollHeight <= n.clientHeight + 2))
    }
    await p.setViewportSize({ width: 1400, height: 900 })
    await p.keyboard.press('Escape')
    await p.evaluate(() => finish())
    await button('最终排名').waitFor()
    await p.waitForTimeout(450)
    await p.screenshot({ path: '/tmp/pitwall-final.png' })
    await button('逐圈成绩').click()
    assert.equal(await board.locator('tbody tr').count(), 100)
    await button('处罚记录').click()
    await board.getByText('DriveThrough').waitFor()
    await button('车手统计').click()
    assert.match(await board.innerText(), /01:03:02/)
    await board.getByLabel('查看赛段').selectOption('')
    await waitRows(32)
    await p.locator('.win11-header button').last().click()
    await p.locator('.win11-header button').nth(-2).click()
    await p.setViewportSize({ width: 1024, height: 768 })
    await p.waitForTimeout(450)
    await p.screenshot({ path: '/tmp/pitwall-light.png' })
    await board.getByLabel('Server', { exact: true }).selectOption('two')
    await board.getByText(/Requires Agent/).waitFor()
    assert.equal(await board.locator('tbody tr').count(), 0)
    assert.deepEqual(await p.evaluate(() => calls), [
      ['one', 'watch'],
      ['one', 'timing'],
      ['two', 'watch']
    ])
    assert.deepEqual(errors, [])
    console.log('Timing UI passed')
  } finally {
    await browser.close()
  }
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})
