import { example } from './samples'
import { tr } from '../../src/i18n'

const now = () => Math.floor(Date.now() / 1000)
export function makeServer(id) {
  let active = example(),
    backup,
    staged,
    channel
  let revision = 1
  const devices = [
    { id, role: 'owner' },
    { id: 'engineer', name: 'Garage 27', role: 'viewer' },
  ]
  const audit = []
  const invites = []
  const state = {
    agentVersion: __AGENT_VERSION__,
    version: 1,
    role: 'owner',
    service: 'stopped',
    installed: true,
    configured: true,
    invites: true,
    rtt: 26,
    metrics: { cpu: 4, usedMB: 2048, totalMB: 8192, uptime: 8460 },
    logs: '[DEMO] Pitwall Agent · Ready',
    jobs: [],
    results: [],
  }
  function publish() {
    const ready = state.service === 'running'
    channel.onmessage(
      structuredClone({
        ...state,
        revision: 'demo-' + revision,
        pending: !!staged,
        backup: !!backup,
        health: { ready, process: ready, pid: ready ? '4720' : '' },
        metrics: { ...state.metrics, cpu: ready ? 18 : 4 },
      }),
    )
  }
  function apply(config) {
    backup = active
    active = config
    revision++
  }
  return function request({ op, input, events }) {
    switch (op) {
      case 'watch':
        channel = events
        publish()
        return
      case 'forget':
        return
      case 'pull':
        return {
          configs: structuredClone(active),
          revision: 'demo-' + revision,
        }
      case 'audit':
        return structuredClone(audit)
      case 'devices':
        return structuredClone(devices)
      case 'change': {
        const index = devices.findIndex((d) => d.id === input.id)
        if (input.role === 'revoke') devices.splice(index, 1)
        else devices[index].role = input.role
        audit.unshift({
          actor: id,
          action: input.role,
          subject: input.id,
          at: now(),
        })
        return structuredClone(devices)
      }
      case 'invites':
        return structuredClone(invites)
      case 'invite': {
        if (input.action === 'create') {
          invites.push({
            ...input,
            id: 'demo-' + invites.length,
            active: true,
            uses: 0,
            devices: 0,
            expires: input.ttl ? now() + input.ttl : null,
          })
        } else {
          const item = invites.find((i) => i.id === input.id)
          item.paused = input.action === 'pause'
          item.revoked = input.action.startsWith('revoke')
          item.active = !item.paused && !item.revoked
        }
        audit.unshift({
          actor: id,
          action: 'invite.' + input.action,
          subject: input.id || 'demo',
          at: now(),
        })
        return { code: 'DEMO-ONLY' }
      }
      case 'config':
        if (state.service === 'running') staged = input.payload
        else {
          apply(input.payload)
          staged = null
        }
        break
      case 'discard':
        staged = null
        break
      case 'restore':
        apply(backup)
        backup = null
        break
      case 'packages':
        events.onmessage(100)
        break
      case 'start':
      case 'restart':
        if (staged) {
          apply(staged)
          staged = null
        }
        state.service = 'running'
        break
      case 'stop':
        state.service = 'stopped'
        break
      default:
        throw Error(tr('此操作仅限桌面端。', 'Desktop app only.'))
    }
    const job = {
      id: input.id,
      actor: id,
      action: op,
      started: now(),
      ended: now(),
      status: 'done',
      revision: 'demo-' + revision,
      detail: 'DEMO',
    }
    state.jobs.unshift(job)
    state.logs +=
      '\n[DEMO] ' + op + ' · ' + state.service + ' · ' + active.event.track
    publish()
    return [job]
  }
}
