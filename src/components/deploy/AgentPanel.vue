<script setup lang="ts">
import { agentStorage } from '../../utils/agentStorage'
import { computed, onUnmounted, watchEffect, ref } from 'vue'
import { inspect, loadConfig, type Tab } from '../../utils/configCheck'
import { agentBanner, completeTask, loadTask, permanentError, retainTask, type Task } from '../../composables/agentSession'
import { Channel, invoke } from '@tauri-apps/api/core'
import { ask } from '../win11/notify'
import { Win11Dialog, Win11Input, Win11Alert, Win11Button, Win11Card, Win11Progress, Win11Select, Win11Tag } from '../win11'
import TechIcons from '../TechIcons.vue'
import ServerIdentity from './ServerIdentity.vue'
import AgentSetup from './AgentSetup.vue'
import AgentUpgrade from './AgentUpgrade.vue'
import { bundledAgent } from './agentVersion'
import AgentError from './AgentError.vue'
import AgentInvites from './AgentInvites.vue'
import AgentActivity from './AgentActivity.vue'
import DeployUploadConfirmDialog from './DeployUploadConfirmDialog.vue'
import { tr, label, roleDescription, duration, type Profile, type Snapshot, type Job, type Device, type AuditRecord } from './agentDisplay'
import type { AllConfigs } from '../../types/configuration'

const props = defineProps<{ configs: AllConfigs }>()
const ruleCheck = computed(() => {
  const result=inspect(props.configs)
  if(selected.value?.port===props.configs.configuration.tcpPort)
    result.warnings.push(tr('ACC 与 Agent 的 TCP 端口相同，请检查监听地址是否冲突。','ACC and Agent share a TCP port. Check binding addresses.'))
  return result
})
const emit = defineEmits<{ fixRules: [tab: Tab]; pull: [value: AllConfigs] }>()
const adding = ref(false)
const details = ref(false)
const reviewing = ref(false)
const reviewRevision = ref('')
const reviewService = ref('')
const storage = 'pitwall.agent.v1'
function readProfiles(): Profile[] {
  try {
    const data = JSON.parse(agentStorage().getItem(storage) || '[]')
    return Array.isArray(data) ? data.filter(p => p?.connectionType === 'agent' && p.id && p.host && p.certificate) : []
  } catch { return [] }
}
const profiles = ref(readProfiles())
const id = ref(agentStorage().getItem(storage + '.selected') || '')
const selected = computed(() => profiles.value.find(p => p.id === id.value))
const profileMap = computed(() => new Map(profiles.value.map(profile => [profile.id, profile])))
const servers = computed(() => profiles.value.map(p => ({
  value: p.id, label: p.name === p.host ? p.host + ':' + p.port : p.name + ' · ' + p.host + ':' + p.port
})))
function selectServer(value: string | number) {
  if (busy.value) return
  adding.value = false
  if (value === id.value) return
  details.value = false
  void disconnect()
  id.value = String(value)
  pending.value = loadTask(id.value)
  save()
}
function paired(p: Profile, installed: boolean) {
  profiles.value.push(p)
  selectServer(p.id)
  notice.value = () => installed
    ? tr('配对完成。如果 ACC Server 已有配置，请先读取。首次使用请先部署配置再启动。', 'Paired. Pull existing settings or deploy new settings before starting.')
    : tr('配对完成', 'Paired')
}
const state = ref<Snapshot>()
const busy = ref(''), error = ref(''), notice = ref<string | (()=>string)>(''), progress = ref(0)
const trying = ref(false)
const connectionError = ref('')

const stopped = computed(() => state.value?.service === 'stopped')
const running = computed(() => state.value?.service === 'running')
const pending = ref<Task | null>(selected.value ? loadTask(id.value) : null)
const outcome = ref('')
const baseline = ref('')
const revisionKey = () => 'pitwall.revision.' + id.value
function rememberRevision(value: string) {
  if (!value) return
  baseline.value = value
  agentStorage().setItem(revisionKey(), value)
}
const retries = ref(0), heartbeat = ref(0), connectedAt = ref(0)
const deviceList = ref<Device[]>([])
const audit = ref<AuditRecord[]>([])
const owner = computed(() => state.value?.role === 'owner')
const manager = computed(() => owner.value || state.value?.role === 'admin')
const locked = computed(() => !!busy.value || !!pending.value || state.value?.jobs?.some(j => j.status === 'running'))
let checking = false
function finish(job: Job) {
  if (!pending.value || pending.value.id !== job.id) return
  outcome.value = job.status
  if (!completeTask(id.value, job.id, job.status)) return
  pending.value = null
  if (job.status === 'done') {
    notice.value = () => tr('已完成','Completed') + ' · ' + label(job.action)
    error.value = ''
    if (job.revision && (job.action === 'config' || baseline.value === state.value?.revision)) {
      rememberRevision(job.revision)
    }
  } else {
    notice.value = ''
    error.value = job.detail || job.status
  }
}
async function reconcile() {
  const task = pending.value
  if (!task || checking || busy.value || !state.value) return
  const session = epoch
  checking = true
  try {
    const [job] = await request<Job[]>('job', task.id)
    if (session !== epoch || task.id !== pending.value?.id) return
    if (job) finish(job)
    else outcome.value = 'missing'
  } catch (e) { if (session === epoch) error.value = String(e) }
  finally { checking = false }
}
async function acknowledge() {
  const task = pending.value
  const device = id.value
  if (!task || !await ask(tr('请确认已核对服务器和任务记录。解除保护后，下一次操作会创建新任务。','Confirm you checked actual state. The next command creates a new job.'))) return
  if (device !== id.value || busy.value || pending.value?.id!==task.id) return
  busy.value='resolve'
  try { await request('resolve',{id:task.id}) }
  catch(e){error.value=String(e);return}
  finally{busy.value=''}
  if (device === id.value && task.id === pending.value?.id && completeTask(device, task.id, 'acknowledged')) {
    pending.value = null
    outcome.value = notice.value = error.value = ''
  }
}
async function submit(op: string, retry = false) {
  const snapshot = state.value
  if (!retry && !snapshot?.revision && !['stop','packages'].includes(op)) throw Error('REVISION_CONFLICT')
  if (!snapshot || !manager.value || (!retry && pending.value)) throw Error('HTTP_403')
  if (op === 'config' && ruleCheck.value.errors.length) return
  const payload = op === 'config' ? JSON.parse(JSON.stringify(props.configs)) : null
  const digest = Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(JSON.stringify(payload))))).join('-')
  const task = retry ? pending.value : { id: crypto.randomUUID(), op, revision: snapshot.revision, digest }
  if (!task || task.op !== op || task.digest !== digest) throw Error('REVISION_CONFLICT')
  retainTask(id.value, task)
  pending.value = task
  outcome.value = 'unknown'
  const [job] = await request<Job[]>(op, { id: task.id, revision: task.revision, payload }, p => { progress.value = p })
  finish(job)
}
async function devices(device?: string, role?: string) {
  const session = epoch
  if (device && role) {
    const prompt = [tr('确认更改设备授权？','Change authorization for this device?'),
      device + ' → ' + label(role), roleDescription(role)].filter(Boolean).join('\n')
    if (!await ask(prompt)) return
  }
  if (epoch !== session || !owner.value) return
  if (busy.value) return
  error.value = ''
  busy.value = 'devices'
  try {
    const list = await request<typeof deviceList.value>(device ? 'change' : 'devices', {id:device,role})
    if (epoch !== session || !owner.value) return
    deviceList.value = list
    const records = await request<typeof audit.value>('audit', null)
    if (epoch === session && owner.value) audit.value = records
  } catch(e) { error.value = String(e) }
  finally { busy.value = '' }
}
let epoch = 0
let timer: ReturnType<typeof setTimeout> | undefined
function save() {
  agentStorage().setItem(storage, JSON.stringify(profiles.value))
  agentStorage().setItem(storage + '.selected', id.value)
}
function request<T>(op: string, input: unknown, receive: (value: any) => void = () => {}) {
  const events = new Channel()
  events.onmessage = receive
  return invoke<T>('agent_request', { profile: selected.value, op, input, events })
}
function disconnect() {
  epoch++
  clearTimeout(timer)
  trying.value = false
  outcome.value = ''
  connectionError.value = notice.value = error.value = ''
  reviewing.value = false
  state.value = undefined
  deviceList.value = []
  audit.value = []
  return invoke('agent_disconnect').catch(() => {})
}
function connect() {
  const ended = disconnect()
  pending.value = loadTask(id.value)
  baseline.value = agentStorage().getItem(revisionKey()) || ''
  outcome.value = ''
  heartbeat.value = retries.value = 0
  if (!selected.value) return
  const session = epoch
  let failures = 0
  trying.value = true
  async function watch() {
    if (session !== epoch) return
    try {
      await request('watch', null, (snapshot: Snapshot) => {
        if (session !== epoch) return
        if (!state.value) connectedAt.value = Date.now()
        heartbeat.value = Date.now()
        if (!baseline.value) rememberRevision(snapshot.revision)
        if (snapshot.role !== 'owner') { deviceList.value = []; audit.value = [] }
        connectionError.value = ''
        state.value = snapshot
        void reconcile()
        failures = 0
      })
    } catch (e) {
      if (session !== epoch) return
      connectionError.value = String(e)
      state.value = undefined
      reviewing.value = false
      if (permanentError(String(e))) { trying.value = false; return }
      retries.value++
      const delay = [1, 2, 4, 8, 15, 30][Math.min(failures++, 5)]
      timer = setTimeout(watch, delay * 1000 + Math.random() * 350)
    }
  }
  void ended.then(watch)
}
onUnmounted(disconnect)
function upgraded() {
  connect()
  notice.value = () => tr('Agent 已升级至 ','Agent upgraded to ') + bundledAgent
}
function review() {
  if (!state.value || locked.value || ruleCheck.value.errors.length) return
  reviewRevision.value = state.value.revision
  reviewService.value = state.value.service
  reviewing.value = true
}
function confirmSettings() {
  reviewing.value = false
  if (locked.value || !manager.value || state.value?.revision !== reviewRevision.value || state.value.service !== reviewService.value) {
    error.value = 'REVISION_CONFLICT'
    return
  }
  void run('config')
}

async function run(op: string, file?: string, retry = false) {
  if (op === 'config' && ruleCheck.value.errors.length) return
  const warnings: Record<string, string> = {
    forget: tr('移除本机凭据？请同时在服务器撤销设备。','Remove local credential? Revoke this device on the server too.'),
    packages: tr('安装或替换 ACC Server 程序？','Install or replace the ACC server executable?'),
    stop: tr('停止 ACC Server 会立即中断当前赛事。确定要停止吗？','Stopping ACC Server will interrupt the current session. Stop now?'),
    restart: tr('重启将中断赛事并应用待生效配置。继续？','Restart and apply pending settings? This interrupts the session.'),
    config: !retry ? '' : running.value ? tr('暂存配置，下一次启动时生效？','Stage settings for the next start?') : tr('部署当前配置？','Deploy current settings?'),
    pull: tr('用服务器当前配置覆盖本地编辑内容？','Replace local edits with active settings?'),
    restore: tr('恢复上一版配置？','Restore previous settings?'),
    discard: tr('删除待生效配置？','Discard pending settings?')
  }
  const session = epoch
  if (busy.value || (pending.value && !retry && !['result','pull','forget'].includes(op))) return
  if (pending.value && op === 'forget') {
    if (state.value || !permanentError(connectionError.value)) return
    warnings.forget = tr('此设备无法连接，移除本机凭据后将无法继续查询。请记下任务 ID，在服务器核对结果并撤销旧设备。继续？','You will lose access. Save the job ID, verify the outcome on the server and revoke this device. Continue?') + ' ' + pending.value.id
  }
  const viewedRevision = state.value?.revision
  const viewedService = state.value?.service
  if (op === 'config' && !retry && baseline.value !== viewedRevision) {
    if (!await ask(tr('服务器配置已更改。建议取消并重新读取。确认用本地内容覆盖该版本？','Settings changed. Cancel to pull changes, or confirm replacing this version.'))) return
    if (session !== epoch || !viewedRevision) return
  }
  const action = op === 'forget' ? tr('移除本机配对','Forget on this device')
    : op === 'pull' ? tr('读取当前配置','Pull active settings')
    : op === 'config' ? configAction.value
    : op === 'packages' && state.value?.installed ? tr('更新 ACC Server','Update ACC') : label(op)
  if (warnings[op] && !await ask(warnings[op], {
    title: action + ' · ' + (selected.value?.name || ''),
    confirmText: action,
    type: ['stop','restart','forget','discard'].includes(op) ? 'error' : 'warning'
  })) return
  if (session !== epoch || !selected.value) return
  if (!retry && locked.value && !['pull','forget','result'].includes(op)) return
  if (busy.value || (op !== 'forget' && (state.value?.revision !== viewedRevision || state.value?.service !== viewedService))) {error.value='REVISION_CONFLICT';return}
  busy.value = op
  error.value = notice.value = ''
  progress.value = 0
  try {
    if (op === 'forget') {
      disconnect()
      await request('forget', null)
      agentStorage().removeItem(revisionKey())
      pending.value = null
      profiles.value = profiles.value.filter(p => p.id !== id.value)
      details.value = false
      id.value = ''
      save()
    } else if (op === 'pull') {
      const sourceEpoch=epoch
      const pulled = await request<{configs:Partial<AllConfigs>;revision:string}>(op,null)
      const loaded=loadConfig(pulled.configs)
      if (loaded.missing.length && !await ask(tr('以下文件或字段缺失，将采用默认值，不继承本地内容。继续读取？','Missing files or fields will use defaults. Local values will be replaced. Continue?')+'\n\n'+loaded.missing.join('\n'),{title:tr('读取配置','Pull settings')})) return
      if(sourceEpoch!==epoch)return
      rememberRevision(pulled.revision)
      emit('pull', loaded.configs)
      notice.value = () => tr('已读取当前配置','Active settings loaded') + (loaded.migrations.length ? tr(' · 已更新旧赛道名 ', ' · Updated legacy tracks ') + loaded.migrations.join(', ') : '')
    } else if (op === 'result') {
      notice.value = await request<string>(op, file) || ''
    } else {
      await submit(op,retry)
    }
  } catch (e) { error.value = String(e) }
  finally { busy.value = ''; void reconcile() }
}
const service = computed(() => running.value ? tr('运行中','Running') : stopped.value ? tr('已停止','Stopped') : state.value?.service === 'transition' ? tr('切换中','Transitioning') : tr('未知','Unknown'))
const connection = computed(() => {
  if (state.value) return tr('在线', 'Online')
  if (!trying.value && connectionError.value) return tr('连接失败', 'Connection failed')
  if (!trying.value) return tr('已断开', 'Disconnected')
  return retries.value ? tr('正在重连', 'Reconnecting') : tr('正在连接', 'Connecting')
})
watchEffect(() => {
  const snapshot = state.value
  agentBanner.value = {
    status: snapshot ? 'online' : trying.value ? 'connecting' : connectionError.value ? 'error' : 'offline',
    label: connection.value,
    name: selected.value?.name || '',
    stopped: !!snapshot?.unexpectedStop,
    degraded: snapshot?.service === 'running' && snapshot.health?.ready !== true
  }
})

const editing = ref(false)
const draft = ref({ name: '', host: '', port: __AGENT_PORT__ })
const validHost = computed(() => {
  const host = draft.value.host.trim()
  if (!host || /[\s/?#@\\]/.test(host)) return false
  try {
    new URL('https://' + (host.includes(':') ? '[' + host + ']' : host))
    return true
  } catch { return false }
})
const validPort = computed(() => Number.isInteger(draft.value.port) && draft.value.port > 0 && draft.value.port <= 65535)
const addressChanged = computed(() => draft.value.host.trim() !== selected.value?.host || draft.value.port !== selected.value?.port)
function editServer() {
  if (!selected.value || busy.value) return
  const { name, host, port } = selected.value
  draft.value = { name: name === host ? '' : name, host, port }
  editing.value = true
}
function saveServer() {
  if (!selected.value || busy.value || !validHost.value || !validPort.value) return
  if (addressChanged.value) void disconnect()
  const host = draft.value.host.trim()
  Object.assign(selected.value, { name: draft.value.name.trim() || host, host, port: draft.value.port })
  save()
  editing.value = false
}
const memory = computed(() => {
  const metrics = state.value?.metrics
  return metrics?.totalMB ? Math.round(metrics.usedMB / metrics.totalMB * 100) : undefined
})
const configAction = computed(() => running.value ? tr('暂存配置', 'Stage settings') : tr('部署配置', 'Deploy settings'))
const changed = computed(() => !!baseline.value && baseline.value !== state.value?.revision)
</script>

<template>
  <div class="agent">
    <Win11Dialog v-model:visible="editing" :title="tr('编辑服务器', 'Edit server')" width="min(440px, 92vw)">
      <div class="space-y-4 text-sm">
        <div>
          <label for="edit-name">{{ tr('服务器名称', 'Server name') }}</label>
          <Win11Input id="edit-name" v-model="draft.name" :placeholder="draft.host" />
        </div>
        <div>
          <label for="edit-host">{{ tr('服务器地址', 'Host') }}</label>
          <Win11Input id="edit-host" v-model="draft.host" :error="validHost ? '' : tr('请输入 IP 地址或域名', 'Enter an IP address or hostname')" />
        </div>
        <div>
          <label for="edit-port">{{ tr('Agent 端口', 'Agent port') }}</label>
          <Win11Input id="edit-port" v-model.number="draft.port" type="number" :min="1" :max="65535"
            :error="validPort ? '' : tr('请输入 1–65535', 'Enter 1–65535')" />
        </div>
        <p v-if="addressChanged" class="text-win11-text-secondary">
          {{ tr('仅修改本机连接地址，保留原配对。保存后需手动连接。', 'Only the local address changes. Pairing is preserved. Connect manually after saving.') }}
        </p>
      </div>
      <template #footer>
        <Win11Button variant="secondary" @click="editing = false">{{ tr('取消','Cancel') }}</Win11Button>
        <Win11Button :disabled="!!busy || !validHost || !validPort" @click="saveServer">
          {{ addressChanged && trying ? tr('保存并断开','Save and disconnect') : tr('保存','Save') }}
        </Win11Button>
      </template>
    </Win11Dialog>
    <AgentSetup v-if="adding || !selected" :current="selected?.id || ''" :servers="servers" @select="selectServer" @paired="paired" />
    <template v-else>
      <Win11Card>
        <template #title>
          <div class="row">
            <span class="symbol"><TechIcons name="NetworkIcon" /></span>
            <div class="grow">
              <div class="flex items-center gap-2">
                <h3 class="text-base font-semibold">{{ tr('服务器连接', 'Server connection') }}</h3>
                <Win11Tag size="small" :type="state ? 'success' : trying ? 'primary' : connectionError ? 'danger' : 'info'">{{ connection }}</Win11Tag>
              </div>
              <p class="caption" v-if="state">Agent {{ state.agentVersion }} · API {{ state.version }} · {{ label(state.role) }}</p>
              <p class="caption" v-else-if="trying">{{ tr('重试次数', 'Retries') }} {{ retries }}</p>
            </div>
            <AgentUpgrade :key="selected.id" :profile="selected" :state="state" :locked="!!locked" :request="request"
              @busy="busy = $event ? 'upgrade' : ''" @upgraded="upgraded" />
            <Win11Button variant="secondary" :disabled="!!busy" @click="editServer">
              {{ tr('编辑服务器','Edit server') }}
            </Win11Button>
            <Win11Button variant="secondary" :disabled="!!busy" @click="adding = true" icon="plus">
              <template #icon><svg class="w-4 h-4" viewBox="0 0 20 20" stroke="currentColor" stroke-width="1.6"><path d="M3 10h14M10 3v14"/></svg></template>
              {{ tr('添加服务器','Add server') }}
            </Win11Button>
          </div>
          <div class="row mt-4">
            <Win11Select class="picker" :model-value="id" :options="servers" :filterable="servers.length > 5"
              :disabled="!!busy" @change="selectServer">
              <template #trigger><ServerIdentity :profile="selected" /></template>
              <template #option="{ option }">
                <ServerIdentity :profile="profileMap.get(String(option.value))!" :checked="option.value === id" />
              </template>
            </Win11Select>
            <Win11Button :variant="trying ? 'secondary' : 'primary'" :disabled="!!busy" @click="trying ? disconnect() : connect()">
              {{ trying ? tr('断开','Disconnect') : tr('连接','Connect') }}
            </Win11Button>
            <Win11Button variant="ghost" :aria-expanded="details" @click="details = !details">
              {{ tr('连接详情','Details') }}
              <svg class="w-4 h-4 ml-1" :class="{ 'rotate-180': details }" viewBox="0 0 20 20" fill="none" stroke="currentColor"><path d="m4 7 6 6 6-6"/></svg>
            </Win11Button>
          </div>
          <div v-if="details" class="details caption">
            <p>SHA-256 · <code>{{ selected.fingerprint }}</code></p>
            <p>{{ tr('设备 ID', 'Device ID') }} · <code>{{ id }}</code></p>
            <p v-if="state">{{ tr('本次连接', 'Connected') }} {{ duration((heartbeat - connectedAt) / 1000) }} · {{ tr('重试次数', 'Retries') }} {{ retries }}</p>
            <Win11Button variant="secondary" size="small" :disabled="!!busy || (!!pending && (!!state || !permanentError(connectionError)))" @click="run('forget')">
              {{ tr('移除本机配对','Forget on this device') }}
            </Win11Button>
          </div>
        </template>

        <div class="space-y-3">
          <AgentError :error="error || connectionError" />
          <Win11Alert v-if="notice" role="status" type="success" :title="typeof notice==='function'?notice():notice"  closable @close="notice = ''" />
          <Win11Alert v-if="state?.serviceError || state?.unexpectedStop" type="error" role="alert"
            :title="state.unexpectedStop ? tr('ACC Server 意外停止，请检查日志。','Unexpected stop. Check the server logs.') : state.serviceError"
            :description="state.unexpectedStop ? state.serviceError : undefined" />
          <div v-if="pending" class="space-y-2">
            <Win11Alert type="warning" role="status" :title="(state ? tr('正在核对任务','Reconciling job') : tr('连接后核对任务','Connect to check job')) + ' · ' + label(pending.op) + ' · ' + label(outcome || 'unknown')" :description="pending.id" />
            <div class="row">
              <Win11Button variant="secondary" :disabled="!!busy || !state" @click="reconcile">{{ tr('查询结果','Check result') }}</Win11Button>
              <Win11Button v-if="outcome === 'missing' && manager" :disabled="!!busy || (pending.op === 'config' && !!ruleCheck.errors.length)" @click="run(pending.op, undefined, true)">{{ tr('按原任务重试','Retry same ID') }}</Win11Button>
              <Win11Button v-if="['missing','interrupted'].includes(outcome)" variant="secondary" :disabled="!!busy || !state" @click="acknowledge">{{ tr('已人工核对','Resolve manually') }}</Win11Button>
            </div>
          </div>
          <div v-if="busy === 'packages'" role="status">
            <p class="caption mb-2">{{ tr('上传 ACC Server 程序','Uploading ACC') }} · {{ progress }}%</p>
            <Win11Progress :percentage="progress" color="var(--win11-accent)" />
          </div>

          <template v-if="state">
            <div class="summary-cards metrics">
              <article :class="{ positive: running && state.health?.ready, warning: state.unexpectedStop || (running && !state.health?.ready) }">
                <span>ACC Server</span>
                <strong>{{ state.installed ? service : tr('未安装','Not installed') }}</strong>
                <small v-if="running">PID {{ state.health?.pid || '—' }} · {{ state.health?.ready ? tr('端口就绪','Ports ready') : tr('待确认','Unconfirmed') }}</small>
                <small v-else>{{ state.configured === false ? tr('尚未部署配置','No settings deployed') : state.installed ? tr('ACC Server 已安装','ACC installed') : '—' }}</small>
              </article>
              <article>
                <span>{{ tr('连接延迟', 'Latency') }}</span>
                <strong>{{ state.rtt == null ? '—' : state.rtt + ' ms' }}</strong>
                <small>{{ tr('心跳','Heartbeat') }} {{ new Date(heartbeat).toLocaleTimeString(tr('zh-CN','en-US')) }}</small>
              </article>
              <article>
                <span>CPU</span>
                <strong>{{ state.metrics ? state.metrics.cpu + '%' : '—' }}</strong>
                <Win11Progress v-if="state.metrics" class="meter" :percentage="state.metrics.cpu" :stroke-width="4" color="var(--win11-accent)" />
              </article>
              <article>
                <span>{{ tr('内存', 'Memory') }}</span>
                <strong>{{ state.metrics ? state.metrics.usedMB + ' / ' + state.metrics.totalMB + ' MiB' : '—' }}</strong>
                <Win11Progress v-if="memory !== undefined" class="meter" :percentage="memory" :stroke-width="4" color="var(--win11-accent)" />
              </article>
            </div>
            <Win11Alert v-if="state.pending" type="info" :title="tr('配置已暂存，下次启动生效。','Pending settings apply on the next start.')" />
            <Win11Alert v-if="manager && changed" type="warning" :title="tr('服务器配置已变更，请重新读取或核对差异。','Remote settings changed. Pull or review before deploying.')" />
            <template v-if="manager">
              <div class="operation row">
                <div class="copy">
                  <h4>{{ tr('ACC Server 控制', 'Server controls') }}</h4>
                  <p class="caption">
                    <template v-if="state.metrics">{{ tr('主机运行时间','Host uptime') }} {{ duration(state.metrics.uptime) }} · </template>
                    {{ running ? tr('大厅注册状态未知','Lobby status unknown') : tr('启动前请核对赛事配置','Review settings before starting') }}
                  </p>
                </div>
                <div class="row">
                  <Win11Button v-if="owner && stopped" variant="secondary" :disabled="locked" :loading="busy === 'packages'" @click="run('packages')">{{ state.installed ? tr('更新 ACC Server','Update ACC') : tr('安装 ACC Server','Install ACC') }}</Win11Button>
                  <Win11Button v-if="!running" :disabled="locked || !stopped || !state.installed" :loading="busy === 'start'" @click="run('start')">{{ label('start') }}</Win11Button>
                  <template v-else>
                    <Win11Button variant="secondary" :disabled="locked" :loading="busy === 'restart'" @click="run('restart')">{{ label('restart') }}</Win11Button>
                    <Win11Button variant="danger" :disabled="locked" :loading="busy === 'stop'" @click="run('stop')">{{ label('stop') }}</Win11Button>
                  </template>
                </div>
              </div>
              <div class="operation row">
                <div class="copy">
                  <h4>{{ tr('赛事配置', 'Event settings') }}</h4>
                  <p class="caption" :title="state.revision">{{ tr('当前版本','Active revision') }} · {{ state.revision?.slice(0,12) || '—' }}</p>
                </div>
                <div class="row">
                  <Win11Button v-if="state.pending" variant="ghost" :disabled="locked" @click="run('discard')">{{ label('discard') }}</Win11Button>
                  <Win11Button v-else-if="state.backup && stopped" variant="ghost" :disabled="locked" @click="run('restore')">{{ label('restore') }}</Win11Button>
                  <Win11Button variant="secondary" :disabled="locked" :loading="busy === 'pull'" @click="run('pull')">{{ tr('读取当前配置','Pull active settings') }}</Win11Button>
                  <Win11Button :disabled="locked || !(running || stopped) || !!ruleCheck.errors.length" :loading="busy === 'config'" @click="review">{{ configAction }}</Win11Button>
                </div>
              </div>
              <Win11Alert v-if="ruleCheck.errors.length" type="error" role="alert"
                :title="tr('请先修正配置错误', 'Resolve configuration errors before deployment')">
                {{ ruleCheck.errors[0] }}
                <button class="underline ml-2" @click="emit('fixRules', ruleCheck.fixTab)">
                  {{ ruleCheck.fixTab === 'event' ? tr('查看赛事配置', 'Review event') : tr('前往修正', 'Review issue') }}
                </button>
              </Win11Alert>
            </template>
            <Win11Alert v-else type="info" :title="label(state.role) + ' · ' + roleDescription(state.role)" />
          </template>
        </div>
      </Win11Card>
      <AgentActivity v-if="state" :key="id" :state="state" :manager="manager" :owner="owner" :busy="busy"
        :device-id="id" :devices="deviceList" :audit="audit" @devices="devices" @download="run('result', $event)">
        <AgentInvites v-if="state.invites" :profile="selected" :request="request" @changed="devices()" />
        <p v-else class="caption mb-4">{{ tr('创建共享邀请需要 Agent 1.2.0 或更高版本。','Sharing invitations requires Agent 1.2.0 or later.') }}</p>
      </AgentActivity>
      <DeployUploadConfirmDialog v-model="reviewing" :configs="configs" :warnings="ruleCheck.warnings" :title="configAction" :confirm-text="configAction"
        :server="selected" :staging="running" :hint="(running ? tr('ACC Server 运行中，配置将在下次启动或重启时生效。','ACC is running. Settings apply on the next start or restart.') : tr('请核对赛事信息，确认后将替换服务器当前配置。','Review the event before replacing the active settings.'))"
        @confirm="confirmSettings" />
    </template>
  </div>
</template>

<style scoped>
.agent { color: var(--win11-text); overflow-wrap: anywhere; }
.agent :deep(.win11-card) { margin-bottom: 16px; }
.agent :deep(.win11-card:last-child) { margin-bottom: 0; }
.row { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.symbol { @apply w-8 h-8 rounded-md bg-win11-accent/10 text-win11-accent grid place-items-center; }
.picker { flex: 1 1 260px; min-width: 0; }
.picker :deep(.win11-select-trigger) { height: 58px; gap: 12px; }
.picker :deep(.win11-select-option) { padding-block: 10px; }
.agent :deep(.win11-card-header:has(.picker)) { margin-bottom: 0; }
.agent .space-y-3:not(:empty) { margin-top: 16px; }
.agent :deep(.win11-select-trigger > span) { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.agent :deep(.win11-select-trigger > svg) { flex: none; }
.details { display: grid; gap: 6px; margin-top: 12px; justify-items: start; user-select: text; }
.caption { font-size: var(--type-caption); color: var(--win11-text-secondary); }
.operation { padding-top: 14px; border-top: 1px solid var(--win11-border); }
.copy { flex: 1 1 180px; }
.copy h4 { font-weight: var(--weight-emphasis); margin-bottom: 3px; }
.metrics { font-variant-numeric: tabular-nums; }
.metrics .meter { margin: 11px 0 5px; background: var(--win11-border); border-radius: 4px; }
.meter :deep(.win11-progress__bar) { background: transparent; }
@container (max-width: 740px) {
  .agent :deep(.win11-card) { padding: 16px; }
  .agent .metrics { grid-template-columns: repeat(2, minmax(0, 1fr)) !important; }
}
@container (max-width: 600px) {
  .copy { flex-basis: 100%; }
  .agent :deep(.win11-button) { padding-inline: 10px; }
}
@container (max-width: 490px) {
  .picker { flex-basis: 100%; }
}
</style>
