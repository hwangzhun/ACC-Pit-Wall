<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import { ask } from '@tauri-apps/plugin-dialog'
import { Win11Button, Win11Dialog, Win11Input } from '../win11'
import { tr, type Profile, type Snapshot } from './agentDisplay'

const props = defineProps<{ profile: Profile; state?: Snapshot; locked: boolean }>()
const emit = defineEmits<{ begin: []; finish: [error: string] }>()
const open = ref(false)
const username = ref('Administrator')
const password = ref('')
const sshPort = ref(22)
const originalVersion = ref('')
const stage = ref('')
const offered = computed(() => props.state?.version === 2 && ['1.2.0', '1.2.1', '1.2.2'].includes(props.state.agentVersion) &&
  ['admin', 'owner'].includes(props.state.role))
const ready = computed(() => offered.value && props.state?.service === 'stopped' && !props.locked)
const canSubmit = computed(() => ready.value && !stage.value && username.value.trim() && password.value &&
  Number.isInteger(sshPort.value) && sshPort.value > 0 && sshPort.value <= 65535 && sshPort.value !== props.profile.port)
const steps = computed<Record<string,string>>(() => ({
  identity: tr('核对 SSH 指纹','Checking SSH identity'),
  check: tr('核对原设备权限和停服状态','Checking access and server state'),
  login: tr('验证 SSH 管理员','Authenticating administrator'),
  upload: tr('上传 Agent 1.3.0','Uploading Agent 1.3.0'),
  backup: tr('校验安装并备份旧版','Checking installation and backing up'),
  replace: tr('替换程序并启动 Agent','Replacing and restarting Agent'),
  verify: tr('用原设备验证连接和权限','Verifying the original device and role'),
  rollback: tr('正在恢复原版本','Restoring previous version')
}))
const prefix = 'pitwall.ssh.identity.'
function show() {
  if (!ready.value) return
  const ports: number[] = []
  for (const key of Object.keys(localStorage)) {
    if (!key.startsWith(prefix)) continue
    try {
      const [host, port] = JSON.parse(key.slice(prefix.length))
      if (host === props.profile.host.toLowerCase() && Number.isInteger(port)) ports.push(port)
    } catch { /* Ignore unrelated or malformed records. */ }
  }
  sshPort.value = ports.length === 1 ? ports[0] : 22
  originalVersion.value = props.state?.agentVersion || ''
  open.value = true
}
watch(open, value => { if (!value) password.value = '' })
watch(ready, value => { if (!value && !stage.value) open.value = false })
async function upgrade() {
  if (!canSubmit.value) return
  const profile = props.profile
  const host = profile.host, port = sshPort.value
  const key = prefix + JSON.stringify([host.toLowerCase(), port])
  stage.value = 'identity'
  let started = false, failure = ''
  try {
    const pinned = localStorage.getItem(key)
    const fingerprint = await invoke<string>('agent_ssh_identity', {host,port})
    if (pinned && fingerprint !== pinned) throw Error('SSH_KEY_CHANGED')
    if (!pinned && !await ask([tr('请从可信控制台核对 SSH 主机指纹后再继续。','Verify this SSH host key through a trusted console.'),
      host + ' · SSH ' + port, fingerprint].join('\n'), { title: tr('确认 SSH 指纹','Verify SSH host key') })) return
    if (localStorage.getItem(key) !== pinned) throw Error('SSH_KEY_CHANGED')
    if (!ready.value || profile.id !== props.profile.id) throw Error('SSH_UPGRADE_STATUS')
    const events = new Channel<string>()
    events.onmessage = value => { if (stage.value && steps.value[value]) stage.value = value }
    started = true
    emit('begin')
    const result = invoke<void>('agent_upgrade', { profile, events, loginInfo: {
      username: username.value.trim(), password: password.value, sshPort: port, fingerprint
    } })
    password.value = ''
    await result
    if (!pinned && !localStorage.getItem(key)) localStorage.setItem(key, fingerprint)
  } catch (e) { failure = String(e) }
  finally {
    password.value = stage.value = ''
    open.value = false
    if (started || failure) emit('finish',failure)
  }
}
</script>

<template>
  <div v-if="offered || stage" class="upgrade">
    <div>
      <strong>Agent {{ state?.agentVersion || originalVersion }} → 1.3.0</strong>
      <p>{{ stage ? steps[stage] : state?.service !== 'stopped'
        ? tr('请先停止 ACC 专服，再升级 Agent。','Stop ACC before upgrading the Agent.')
        : tr('接入专服控制台计时和本机 UDP 天气。保留原有配对和权限。','Adds console timing and local UDP weather. Keeps paired devices and permissions.') }}</p>
    </div>
    <Win11Button variant="secondary" :disabled="!ready || !!stage" @click="show">{{ tr('升级 Agent','Upgrade Agent') }}</Win11Button>
  </div>
  <Win11Dialog v-model="open" :title="tr('升级 Agent 至 1.3.0','Upgrade Agent to 1.3.0')" width="min(500px, 94vw)"
    :show-close="!stage" :close-on-click-modal="false">
    <div class="form">
      <strong>{{ profile.name }} · {{ profile.host }} · Agent {{ profile.port }}</strong>
      <template v-if="!stage">
        <p>{{ tr('更新 Agent 和专服启动配置，连接会短暂中断。启动或原设备验证失败时自动回滚。','Updates the Agent and ACC service launch configuration. Expect a short disconnect. Failed startup or device verification triggers rollback.') }}</p>
        <div class="fields">
          <div><label for="upgrade-user">{{ tr('SSH 用户名','SSH username') }}</label><Win11Input id="upgrade-user" v-model="username" autocomplete="off" /></div>
          <div><label for="upgrade-port">{{ tr('SSH 端口','SSH port') }}</label><Win11Input id="upgrade-port" v-model.number="sshPort" type="number" :min="1" :max="65535" /></div>
        </div>
        <div><label for="upgrade-password">{{ tr('SSH 密码','SSH password') }}</label><Win11Input id="upgrade-password" v-model="password" type="password" autocomplete="off" show-password-toggle /></div>
        <p>{{ tr('使用 Windows 管理员账户。密码仅用于本次 SSH 连接。','Use a Windows administrator account. The password is used for this SSH connection only.') }}</p>
      </template>
      <template v-else>
        <strong role="status">{{ steps[stage] }}</strong>
        <p>{{ tr('请保持客户端打开，等待自动重连。','Keep the app open until it reconnects.') }}</p>
      </template>
    </div>
    <template #footer>
      <Win11Button v-if="!stage" variant="secondary" @click="open=false">{{ tr('取消','Cancel') }}</Win11Button>
      <Win11Button :disabled="!canSubmit" :loading="!!stage" @click="upgrade">{{ stage ? tr('升级中','Upgrading') : tr('确认升级','Confirm upgrade') }}</Win11Button>
    </template>
  </Win11Dialog>
</template>

<style scoped>
.upgrade { display:flex; flex-wrap:wrap; align-items:center; justify-content:space-between; gap:12px; padding:12px 16px; border:1px solid var(--win11-border); border-radius:8px; background:color-mix(in srgb,var(--win11-accent) 6%,var(--win11-surface)); }
.upgrade p,.form p { color:var(--win11-text-secondary); font-size:var(--type-caption); line-height:1.6; }
.form { display:grid; gap:14px; overflow-wrap:anywhere; }
.fields { display:grid; grid-template-columns:minmax(0, 2fr) minmax(100px, 1fr); gap:12px; }
.form label { display:block; margin-bottom:5px; }
</style>
