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
  serverTime?: number
  liveTiming?: import('../timing/model').Timing
  health?: {process?:boolean;ready?:boolean;pid?:string}
  unexpectedStop?:boolean; agentVersion:string; role:string; version:number; rtt?:number
  metrics?: { cpu: number; usedMB: number; totalMB: number; uptime: number }
  configured?: boolean
  serviceError?: string
  service: string; installed: boolean; pending: boolean; backup: boolean
  revision: string; logs?: string; jobs?: Job[]; results: string[]
}

export interface Device { id: string; role: string }
export interface AuditRecord { actor: string; action: string; subject: string; at: number }

const names: Record<string, [string, string]> = {
  owner: ['所有者', 'Owner'], admin: ['管理员', 'Admin'], viewer: ['只读', 'Viewer'], revoke: ['撤销', 'Revoke'],
  config: ['提交配置', 'Submit settings'], packages: ['安装专服', 'Install ACC'],
  start: ['启动', 'Start'], restart: ['重启', 'Restart'], stop: ['停止', 'Stop'],
  discard: ['取消暂存', 'Discard pending'], restore: ['恢复上一版', 'Restore previous'],
  done: ['已完成', 'Completed'], failed: ['失败', 'Failed'], running: ['执行中', 'In progress'],
  missing: ['未找到记录', 'No record'], interrupted: ['已中断', 'Interrupted'], unknown: ['等待确认', 'Awaiting confirmation']
}
export function label(key: string) {
  return names[key] ? tr(...names[key]) : key
}
export function duration(seconds: number) {
  const minutes = Math.floor(seconds / 60)
  const hours = Math.floor(minutes / 60)
  if (hours) return hours + ' h ' + minutes % 60 + ' min'
  return minutes ? minutes + ' min' : Math.floor(seconds) + ' s'
}
