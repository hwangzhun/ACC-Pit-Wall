<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Win11Button, Win11Card, Win11Empty, Win11Tag } from '../win11'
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
  { id: 'jobs', title: tr('近期任务', 'Recent jobs'), count: props.state.jobs?.length, visible: props.manager },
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
function timestamp(at: number) {
  return at ? new Date(at * 1000).toLocaleString() : '—'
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
    <div v-if="active === 'jobs' && manager" class="records">
      <Win11Empty v-if="!state.jobs?.length" :description="tr('暂无任务记录', 'No recent jobs')" />
      <div v-for="job in state.jobs" :key="job.id" class="record">
        <Win11Tag size="small" :type="job.status === 'done' ? 'success' : job.status === 'running' ? 'primary' : 'danger'">{{ label(job.status) }}</Win11Tag>
        <strong>{{ label(job.action) }}</strong>
        <span class="secondary" :title="job.actor">{{ job.actor === deviceId ? tr('本机','This device') : job.actor?.slice(0,8) }}</span>
        <time>{{ timestamp(job.started) }}</time>
        <details v-if="job.id" class="secondary">
          <summary>{{ tr('详情', 'Details') }}</summary>
          <code>{{ job.id }}</code>
        </details>
        <p v-if="job.detail" class="w-full secondary">{{ job.detail }}</p>
      </div>
    </div>
    <template v-else-if="active === 'logs' && manager">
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
      <div class="flex justify-between items-center gap-2">
        <strong>{{ tr('已授权设备', 'Authorized devices') }}</strong>
        <Win11Button size="small" variant="secondary" :loading="busy === 'devices'" :disabled="!!busy" @click="emit('devices')">{{ tr('刷新', 'Refresh') }}</Win11Button>
      </div>
      <div class="record" v-for="device in devices" :key="device.id">
        <code class="grow">{{ device.id }}</code>
        <Win11Tag size="small">{{ label(device.role) }}</Win11Tag>
        <span v-if="device.id === deviceId" class="secondary">{{ tr('本机','This device') }}</span>
        <template v-else>
          <Win11Button v-for="role in ['viewer','admin','owner','revoke']" :key="role" size="small"
            :variant="role === 'revoke' ? 'danger' : 'secondary'" :disabled="!!busy || device.role === role"
            @click="emit('devices', device.id, role)">{{ label(role) }}</Win11Button>
        </template>
      </div>
      <h4 class="font-semibold mt-4">{{ tr('授权记录', 'Access history') }}</h4>
      <div class="records">
        <p class="record secondary" v-for="(item, index) in audit" :key="index">
          {{ timestamp(item.at) }} · {{ item.actor }} · {{ label(item.action) }} · {{ item.subject }}
        </p>
      </div>
    </div>
  </Win11Card>
</template>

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
.record strong { font-weight: var(--weight-emphasis); }
.record time { margin-left: auto; }
.secondary, time { color: var(--win11-text-secondary); font-size: var(--type-caption); }
summary { cursor: pointer; }
.logs { white-space: pre-wrap; padding: 14px; border-radius: 8px; background: var(--win11-bg); font-size: var(--type-caption); }
.win11-empty { padding: 18px; }
.win11-empty :deep(svg) { width: 34px; height: 34px; }
</style>
