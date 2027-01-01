<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Win11Button, Win11Card, Win11Empty, Win11Tag, Win11Select } from '../win11'
import { label, tr, type Device, type AuditRecord, type Snapshot } from './agentDisplay'

const props = defineProps<{
  state: Snapshot
  manager: boolean
  owner: boolean
  busy: string
  deviceId: string
  devices: Device[]
  audit: AuditRecord[]
}>()
const emit = defineEmits<{ devices: [device?: string, role?: string]; download: [name: string] }>()
const sections = computed(() => [
  { id: 'logs', title: tr('服务器日志', 'Server logs'), visible: props.manager },
  { id: 'results', title: tr('成绩下载', 'Results'), count: props.state.results.length, visible: true },
  { id: 'devices', title: tr('设备与审计', 'Devices and audit'), visible: props.owner }
].filter(section => section.visible))
const active = ref(sections.value[0].id)
watch(sections, list => {
  if (!list.some(section => section.id === active.value)) active.value = list[0].id
})
function select(value: string) {
  active.value = value
  if (value === 'devices') emit('devices')
}
const roles = computed(() => ['viewer','admin','owner'].map(value => ({ value, label: label(value) })))
function deviceLabel(id: string) {
  if (id === props.deviceId) return tr('本机','This device')
  if (id === 'local') return tr('服务器','Server')
  return props.devices.find(d => d.id === id)?.name || id.slice(0,8)
}
function subject(item: AuditRecord) {
  if (item.action.startsWith('invite.') || (item.action === 'pair' && item.actor !== item.subject))
    return tr('邀请','Invite') + ' · ' + item.subject.slice(0,8)
  return item.subject === 'all' ? tr('所有设备','All devices') : deviceLabel(item.subject)
}
function timestamp(at: number) {
  return at ? new Date(at * 1000).toLocaleString(tr('zh-CN','en-US')) : '—'
}
</script>

<template>
  <Win11Card>
    <template #title>
      <div class="sections">
        <button v-for="section in sections" :key="section.id" :aria-pressed="section.id === active" @click="select(section.id)">
          {{ section.title }} <span v-if="section.count != null">{{ section.count }}</span>
        </button>
      </div>
    </template>
    <template v-if="active === 'logs' && manager">
      <pre v-if="state.logs" class="logs records">{{ state.logs }}</pre>
      <Win11Empty v-else :description="tr('暂无服务器日志','No server logs yet')" />
    </template>
    <div v-else-if="active === 'results'" class="records">
      <Win11Empty v-if="!state.results.length" :description="tr('暂无成绩文件。启用 dumpLeaderboards 后，赛段结束时会生成成绩。','No results yet. Enable dumpLeaderboards to save results at the end of a session.')" />
      <div class="record" v-for="name in state.results" :key="name">
        <code class="grow">{{ name }}</code>
        <Win11Button size="small" variant="secondary" :disabled="!!busy" @click="emit('download', name)">{{ tr('下载', 'Download') }}</Win11Button>
      </div>
    </div>
    <div v-else-if="active === 'devices' && owner">
      <slot />
      <section class="access-block">
        <header class="access-heading">
          <h4>{{ tr('已授权设备', 'Authorized devices') }} <span>{{ devices.length }}</span></h4>
          <Win11Button size="small" variant="ghost" :loading="busy === 'devices'" :disabled="!!busy" @click="emit('devices')">{{ tr('刷新', 'Refresh') }}</Win11Button>
        </header>
        <div class="access-list">
          <div v-for="device in devices" :key="device.id" class="access-row">
            <div class="device-symbol" aria-hidden="true">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round">
                <rect x="2" y="4" width="20" height="13" rx="2"/><path d="M12 17v3m-4 0h8"/>
              </svg>
            </div>
            <div class="identity">
              <strong>{{ device.name || (device.id === deviceId ? tr('本机','This device') : tr('未命名设备','Unnamed device')) }}</strong>
              <Win11Tag v-if="device.id === deviceId && device.name" size="small">{{ tr('本机','This device') }}</Win11Tag>
              <details class="secondary device-id">
                <summary>ID · <code>{{ device.id.slice(0,8) }}</code>
                  <template v-if="device.inviteName"> · {{ tr('来自邀请','Via') }} {{ device.inviteName }}</template>
                </summary>
                <p class="select-text">{{ tr('设备','Device') }} ID · <code>{{ device.id }}</code></p>
                <p v-if="device.inviteId" class="select-text">{{ tr('邀请','Invite') }} ID · <code>{{ device.inviteId }}</code></p>
              </details>
            </div>
            <Win11Tag v-if="device.id === deviceId" size="small">{{ label(device.role) }}</Win11Tag>
            <div v-else class="device-actions">
              <label>
                <span class="sr-only">{{ tr('设备角色','Device role') }}</span>
                <Win11Select :model-value="device.role" :options="roles" :disabled="!!busy"
                  @change="value => value !== device.role && emit('devices', device.id, String(value))" />
              </label>
              <Win11Button size="small" variant="secondary" :disabled="!!busy" @click="emit('devices', device.id, 'revoke')">{{ tr('撤销','Revoke') }}</Win11Button>
            </div>
          </div>
        </div>
      </section>
      <details class="access-block history">
        <summary class="access-heading">
          <h4>{{ tr('授权记录', 'Access history') }} <span>{{ audit.length }}</span></h4>
          <svg width="16" height="16" fill="none" stroke="currentColor" viewBox="0 0 16 16"><path d="m3 6 5 5 5-5"/></svg>
        </summary>
        <div class="records">
          <p v-if="!audit.length" class="secondary">{{ tr('暂无授权记录','No access history') }}</p>
          <details v-for="(item, index) in audit" :key="[item.at,item.actor,item.action,item.subject,index].join('-')" class="event">
            <summary>
              <strong>{{ label(item.action) }}</strong>
              <span>{{ deviceLabel(item.actor) }} → {{ subject(item) }}</span>
              <time>{{ timestamp(item.at) }}</time>
            </summary>
            <p class="secondary">{{ tr('操作方','Actor') }} · <code>{{ item.actor }}</code></p>
            <p class="secondary">{{ tr('对象','Target') }} · <code>{{ item.subject }}</code></p>
          </details>
        </div>
      </details>
    </div>
  </Win11Card>
</template>

<style scoped src="./agentAccess.css"></style>
<style scoped>
.sections { display: flex; flex-wrap: wrap; gap: 4px 22px; border-bottom: 1px solid var(--win11-border); }
.sections button {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0 0 12px;
  border-bottom: 2px solid transparent;
  color: var(--win11-text-secondary);
}
.sections button:hover, .sections button[aria-pressed=true] { color: var(--win11-text); }
.sections button[aria-pressed=true] { border-color: var(--win11-accent); font-weight: var(--weight-emphasis); }
.sections span { background: var(--win11-control-bg); padding: 0 6px; border-radius: 5px; font-size: var(--type-caption); }
.records { max-height: 320px; overflow: auto; user-select: text; }
.record { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; padding: 10px 0; }
.record + .record { border-top: 1px solid var(--win11-border); }
.device-symbol { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 8px; color: var(--win11-accent); background: color-mix(in srgb, currentColor 10%, transparent); }
.device-symbol svg { width: 19px; }
.identity { min-width: 0; flex: 1 1 210px; }
.identity strong { margin-right: 8px; }
.device-id, .identity p { margin-top: 4px; }
.device-actions { display: flex; align-items: center; gap: 10px; }
.device-actions label { width: 158px; min-width: 0; }
.history > summary { list-style: none; }
.history[open] > summary svg { transform: rotate(180deg); }
.event { padding: 10px 4px; }
.event + .event { border-top: 1px solid var(--win11-border); }
.event summary { display: grid; align-items: center; gap: 6px 16px; grid-template-columns: minmax(120px,1fr) 2fr auto; }
.device-id summary:hover, .event summary:hover strong, .history > summary:hover { color: var(--win11-accent); }
.event p { margin-top: 6px; }
@container (max-width: 630px) {
  .event summary { grid-template-columns: 1fr auto; }
  .event span { grid-column: 1 / -1; grid-row: 2; }
  .device-actions { width: 100%; justify-content: flex-end; }
  .identity { flex-basis: 120px; }
}
.secondary, time { color: var(--win11-text-secondary); font-size: var(--type-caption); }
summary { cursor: pointer; }
.logs { white-space: pre-wrap; padding: 14px; border-radius: 8px; background: var(--win11-bg); font-size: var(--type-caption); }
.win11-empty { padding: 18px; }
.win11-empty :deep(svg) { width: 34px; height: 34px; }
</style>
