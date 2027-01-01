import { currentLanguage } from '../../i18n'

export const tr = (zh: string, en: string) => currentLanguage.value === 'zh' ? zh : en

export interface Profile {
  connectionType: 'agent'
  name: string
  id: string
  host: string
  port: number
  certificate: string
  fingerprint: string
}
export interface Job { actor:string; started:number; ended:number; revision?:string; id: string; action: string; status: string; detail: string }
export interface Snapshot {
  health?: {process?:boolean;ready?:boolean;pid?:string}
  selfUpdate?: boolean; invites?: boolean; unexpectedStop?:boolean; agentVersion:string; role:string; version:number; rtt?:number
  metrics?: { cpu: number; usedMB: number; totalMB: number; uptime: number }
  configured?: boolean
  serviceError?: string
  service: string; installed: boolean; pending: boolean; backup: boolean
  revision: string; logs?: string; jobs?: Job[]; results: string[]
}

export interface Device { name?: string; inviteName?: string; inviteId?: string; id: string; role: string }
export interface AuditRecord { actor: string; action: string; subject: string; at: number }

const names: Record<string, [string, string]> = {
  'agent.update': ['请求升级 Agent', 'Agent update requested'],
  acknowledge:['确认任务','Acknowledge'],reset:['重置','Reset'],
  pair: ['配对', 'Pair'], 'invite.create': ['创建邀请', 'Create invite'], 'invite.copy': ['读取邀请', 'Read invite'],
  'invite.rotate': ['更换邀请码', 'Rotate invite'], 'invite.pause': ['暂停邀请','Pause invite'],
  'invite.resume': ['恢复邀请','Resume invite'], 'invite.revoke': ['撤销邀请','Revoke invite'],
  'invite.revokeDevices': ['撤销邀请和设备','Revoke invite and devices'],
  owner: ['赛事总监', 'Race Director'],
  admin: ['赛车工程师', 'Race Engineer'],
  viewer: ['数据工程师', 'Data Engineer'],
  revoke: ['撤销', 'Revoke'],
  config: ['提交配置', 'Submit settings'], packages: ['安装 ACC Server', 'Install ACC'],
  start: ['启动', 'Start'], restart: ['重启', 'Restart'], stop: ['停止', 'Stop'],
  discard: ['取消暂存', 'Discard pending'], restore: ['恢复上一版', 'Restore previous'],
  done: ['已完成', 'Completed'], failed: ['失败', 'Failed'], running: ['执行中', 'In progress'],
  missing: ['未找到记录', 'No record'], interrupted: ['已中断', 'Interrupted'], unknown: ['等待确认', 'Awaiting confirmation']
}
export function label(key: string) {
  return names[key] ? tr(...names[key]) : key
}
export function roleDescription(role: string) {
  switch (role) {
    case 'viewer':
      return tr('仅可查看服务器状态和下载成绩。', 'Can only view server status and download results.')
    case 'admin':
      return tr('可查看状态和日志、下载成绩、部署配置及启停 ACC Server。',
        'Can view status and logs, download results, deploy settings and control ACC Server.')
    case 'owner':
      return tr('拥有全部权限，包括管理邀请、授权设备和升级 Agent。',
        'Has full access, including managing invitations, authorizing devices and upgrading the Agent.')
    default:
      return ''
  }
}
export function duration(seconds: number) {
  const minutes = Math.floor(seconds / 60)
  const hours = Math.floor(minutes / 60)
  if (hours) return hours + ' h ' + minutes % 60 + ' min'
  return minutes ? minutes + ' min' : Math.floor(seconds) + ' s'
}
