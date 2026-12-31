const {chromium}=require('playwright')
const assert=require('node:assert/strict')
;(async()=>{
 const browser=await chromium.launch({executablePath:process.env.PITWALL_CHROME || '/usr/bin/google-chrome'})
 try{
 const p=await browser.newPage()
 p.setDefaultTimeout(4000)
 const errors=[]
 p.on('pageerror',e=>errors.push(e.message))
 await p.addInitScript(()=>{
 localStorage.setItem('pitwall.agent.v1',JSON.stringify([{connectionType:'agent',id:'fake',name:'Test',host:'localhost',port:9843,certificate:'fixture'}]))
 localStorage.setItem('pitwall.agent.v1.selected','fake')
 window.ops=[];window.ids=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>1,invoke:async(cmd,a)=>{
 if(cmd==='get_preset_list')return []
 if(['get_server_list','get_connection_status','connect','test_connection'].includes(cmd))window.ops.push(cmd)
 if(cmd==='plugin:dialog|ask')return true
 if(cmd==='agent_disconnect')window.ops.push('disconnect')
 if(cmd==='agent_request'){
 window.ops.push(a.op)
 if(a.op==='watch'){
 if (window.failure) throw new Error(window.failure)
 window.update=(service)=>a.events.onmessage({version:2,role:'owner',health:{ready:true},agentVersion:'1.1.0',revision:window.revision||'v1',service,installed:true,unexpectedStop:service==='stopped',jobs:[{action:'restart',status:'done'}],results:[]});window.update('running');return new Promise(()=>{})}
 if(a.op==='job')return window.resolved?[{id:a.input,action:'restart',status:'done'}]:[]
 if(a.op==='restart'){window.ids.push(a.input.id);throw Error('Simulated response lost')}
 }
 }}
 })
 await p.goto('http://127.0.0.1:4971')
 const tab=t=>p.locator('.win11-sidebar-item').filter({hasText:t}).click()
 await tab('部署')
 const btn=name=>p.getByRole('button',{name,exact:true})
 await btn('重启').click()
 await btn('按原任务重试').waitFor()
 assert(await btn('重启').isDisabled())
 await btn('按原任务重试').click()
 await p.waitForFunction(()=>ids.length===2)
 assert.equal(await p.evaluate(()=>new Set(ids).size),1)
 await tab('网络配置');await p.waitForTimeout(500)
 assert.deepEqual(await p.evaluate(()=>ops.filter(o=>o==='watch'||o==='disconnect')),['disconnect','watch'])
 await p.evaluate(()=>window.update('stopped'))
 await p.getByText('意外停服',{exact:true}).waitFor()
 await tab('部署')
 await p.reload()
 await tab('部署')
 await btn('按原任务重试').waitFor()
 await p.evaluate(()=>{window.resolved=true;window.update('running')})
 await btn('按原任务重试').waitFor({state:'hidden'})
 assert.equal(await p.evaluate(()=>localStorage.getItem('pitwall.pending.fake')),null)
 await btn('断开').click()
 await p.evaluate(()=>window.revision='v2')
 await btn('连接').click()
 await p.getByText(/服务器配置已变更/).waitFor()
 await btn('断开').click()
 await p.evaluate(()=>window.failure='NETWORK')
 await btn('连接').click()
 await p.getByText(/通信中断/).waitFor()
 await p.evaluate(()=>window.failure='')
 await btn('重启').waitFor()
 await btn('断开').click()
 await p.evaluate(()=>window.failure='HTTP_401')
 await btn('连接').click()
 await p.getByText(/设备授权失效/).waitFor()
 const count = await p.evaluate(()=>ops.length)
 await p.waitForTimeout(1600)
 assert.equal(await p.evaluate(()=>ops.length),count)
 assert.equal(await p.getByText(/旧版连接|SSH ·/).count(),0)
 assert(!await p.evaluate(()=>ops.some(op=>['get_server_list','get_connection_status','connect','test_connection'].includes(op))))
 assert.deepEqual(errors,[])
 console.log('PASS restart retry, same ID, page switch, alert, reload reconciliation, revision, manual disconnect, network retry, 401 stop, no legacy IPC')
 }finally{await browser.close()}
})()
