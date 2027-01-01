import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { completeTask, loadTask, message, permanentError, retainTask } from './agentSession'

beforeEach(() => {
  const data = new Map<string,string>()
  vi.stubGlobal('localStorage', {getItem:(k:string)=>data.get(k),setItem:(k:string,v:string)=>data.set(k,v),removeItem:(k:string)=>data.delete(k)})
})
afterEach(()=>vi.unstubAllGlobals())
test('a lost restart response does not authorize another restart',()=>{
  const task={id:'first',op:'restart',revision:'v1',digest:'test'}
  retainTask('A',task)
  expect(()=>retainTask('A',{...task,id:'second'})).toThrow()
  expect(completeTask('A','first','interrupted')).toBe(false)
  expect(completeTask('A','other','done')).toBe(false)
  expect(loadTask('A')).toEqual(task)
  expect(loadTask('B')).toBeNull()
  expect(completeTask('A','first','done')).toBe(true)
  expect(loadTask('A')).toBeNull()
})
test('retry only transient errors',()=>{
  for (const e of ['CREDENTIAL','CERTIFICATE','HTTP_401','HTTP_403','API version mismatch']) expect(permanentError(e)).toBe(true)
  for (const e of ['NETWORK','HTTP_503','HTTP_423','elapsed']) expect(permanentError(e)).toBe(false)
})

test('SSH login, transport and Windows authorization failures stay distinct', () => {
  const codes = ['SSH_AUTH','SSH_PASSWORD_UNAVAILABLE','SSH_AUTH_REJECTED','SSH_AUTH_EXPIRED',
    'SSH_AUTH_TIMEOUT','SSH_AUTH_DISCONNECTED','SSH_NEED_ADMIN']
  for (const zh of [true,false]) {
    const messages = codes.map(code => message(code+' private',zh))
    expect(new Set(messages).size).toBe(codes.length)
    expect(messages.join(' ')).not.toContain('private')
  }
  expect(message('SSH_AUTH_REJECTED',true)).not.toContain('管理员权限')
  expect(message('SSH_PASSWORD_UNAVAILABLE',true)).toContain('未发送密码')
  expect(message('SSH_NEED_ADMIN',true)).toContain('已登录')
})

test('deployment failures point to a specific stage without echoing server output', () => {
  expect(message('SSH_ACC_REGISTER Install.ps1:40 exit=-1', true)).toContain('ACCServerService.wrapper.log')
  expect(message('SSH_AGENT_REGISTER', false)).toContain('PitWallService.wrapper.log')
  expect(message('SSH_SERVICE_START', true)).toContain('logs')
  expect(message('SSH_DATA_INCOMPLETE', true)).toContain('私钥')
  expect(message('SSH_INSTALL', true)).toContain('Check-PitWall.cmd')
  for (const stage of 'PREPARE VERIFY FOLDERS DATA_ACL AGENT_COPY INIT EXTRACT ACC_REGISTER AGENT_REGISTER ACC_ACCOUNT AGENT_ACCOUNT ACC_ACL AGENT_ACL SERVICE_ACL RECOVERY EVENT_LOG SERVICE_START FIREWALL PAIR_FAILED'.split(' ')) {
    for (const zh of [true,false]) {
      const text=message('SSH_'+stage+' private',zh)
      expect(text).not.toBe(message('SSH_INSTALL',zh))
      expect(text).not.toContain('private')
    }
  }
})
