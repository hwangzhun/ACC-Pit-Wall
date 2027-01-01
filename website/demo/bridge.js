// This is the only implementation of Tauri IPC included in the website.
import { example } from './samples'
import { plans } from '../plans'
import { tr } from '../../src/i18n'
import { makeServer } from './server'

export class Channel {
  onmessage() {}
}
const copy = (value) => JSON.parse(JSON.stringify(value))
const presets = new Map()
const servers = new Map()
export const host = 'gt.pitwall.example'
function profile(port = __AGENT_PORT__) {
  const id = 'demo-' + (servers.size + 1)
  servers.set(id, makeServer(id))
  return {
    id,
    port,
    host,
    connectionType: 'agent',
    name: 'Pitwall GT · DEMO',
    certificate: 'demo',
    fingerprint: 'DEMO',
  }
}
const first = profile()
const storage = new Map([
  ['pitwall.agent.v1', JSON.stringify([first])],
  ['pitwall.agent.v1.selected', first.id],
])
export function agentStorage() {
  return memory
}
const memory = {
  getItem: (key) => storage.get(key) ?? null,
  setItem: (key, value) => storage.set(key, String(value)),
  removeItem: (key) => storage.delete(key),
}

function save(name, description, configs, previous) {
  if (presets.has(name) && previous !== presets.get(name)) {
    throw Error(
      tr('同名预设已存在。', 'A preset with this name already exists.'),
    )
  }
  const now = new Date().toISOString()
  presets.set(name, {
    name,
    description,
    configs: copy(configs),
    track: configs.event.track,
    carGroup: configs.settings.carGroup,
    createdAt: previous?.createdAt || now,
    updatedAt: now,
  })
}
for (const plan of plans)
  save(plan.track, plan.minutes.reduce((a, b) => a + b) + ' min', example(plan))

export async function invoke(command, args = {}) {
  const { name, description, configs, oldName, newName } = args
  switch (command) {
    case 'get_preset_list':
      return [...presets.values()].map(({ configs, ...item }) => item)
    case 'load_preset_cmd':
      return copy(presets.get(name))
    case 'save_preset_cmd':
      return save(name, description, configs)
    case 'update_preset_cmd': {
      const old = presets.get(name)
      return save(name, args.new_description ?? old.description, configs, old)
    }
    case 'rename_preset_cmd': {
      const old = presets.get(oldName)
      save(newName, args.newDescription ?? old.description, old.configs, old)
      if (newName !== oldName) presets.delete(oldName)
      return
    }
    case 'delete_preset_cmd':
      return presets.delete(name)
    case 'agent_disconnect':
      return
    case 'agent_ssh_identity':
      return 'DEMO · ' + host
    case 'agent_bootstrap':
      for (const step of ['check', 'agent', 'acc', 'install', 'pair']) {
        args.events.onmessage(step)
        await new Promise((resolve) => setTimeout(resolve, 250))
      }
      return profile(args.setup.port)
    case 'agent_pair':
      return profile(args.port)
    case 'agent_request':
      return servers.get(args.profile.id)(args)
    default:
      throw Error(
        tr('此功能仅限桌面端。', 'Available in the desktop app only.'),
      )
  }
}
