<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import { ask } from '@tauri-apps/plugin-dialog'
import { Win11Alert, Win11Button, Win11Card, Win11Divider, Win11Input, Win11Select } from '../win11'
import TechIcons from '../TechIcons.vue'
import AgentError from './AgentError.vue'
import { tr, type Profile } from './agentDisplay'

defineProps<{ servers: { value: string; label: string }[]; current: string }>()
const emit = defineEmits<{ paired: [profile: Profile, installed: boolean]; select: [id: string] }>()
const busy = ref(''), error = ref('')
const name = ref(''), host = ref(''), port = ref(9843), bundle = ref('')
const manual = ref(false)
const sshPort = ref(22), username = ref('Administrator'), password = ref('')
const root = ref('C:\\ACC_Server')
const stage = ref('')
const changedKey = ref<{ key: string; previous: string; observed: string }>()
const consoleKey = ref('')
const verified = computed(() => consoleKey.value.trim() === changedKey.value?.observed)
function clearReview() {
  changedKey.value = undefined
  consoleKey.value = ''
}
watch([host, sshPort, manual], clearReview)
const steps = computed<Record<string,string>>(() => ({
  identity: tr('读取 SSH 主机指纹','Reading SSH host key'),
  login: tr('验证 SSH 管理员账户','Authenticating SSH administrator'),
  check: tr('检查服务和安装目录','Checking services and installation directory'),
  agent: tr('通过 SFTP 上传 Agent 和服务组件','Uploading Agent and service files via SFTP'),
  acc: tr('通过 SFTP 上传 ACC 专服包','Uploading the ACC package via SFTP'),
  install: tr('校验文件并注册 Windows 服务','Verifying files and registering Windows services'),
  reuse: tr('验证已有 Agent','Checking existing Agent'),
  pair: tr('SSH 已断开，正在配对 Agent','SSH closed. Pairing Agent')
}))
const validPort = (value:number) => Number.isInteger(value) && value > 0 && value <= 65535
const canSetup = computed(() => host.value.trim() && username.value.trim() && password.value &&
  root.value.trim() && validPort(port.value) && validPort(sshPort.value) && port.value !== sshPort.value &&
  (!changedKey.value || verified.value))

const canPair = computed(() => host.value.trim() && bundle.value.trim() && validPort(port.value))
function useProfile(p: Profile) {
  emit('paired', { ...p, name: name.value.trim() || p.host }, !manual.value)
}
function toggleSetup() {
  manual.value = !manual.value
  bundle.value = password.value = error.value = ''
}
async function setup() {
  if (busy.value || !canSetup.value) return
  const address = host.value.trim()
  const ssh = sshPort.value
  const key = 'pitwall.ssh.identity.' + JSON.stringify([address.toLowerCase(),ssh])
  busy.value = 'setup'
  stage.value = 'identity'
  error.value = ''
  try {
    const fingerprint = await invoke<string>('agent_ssh_identity',{host:address,port:ssh})
    const pinned = localStorage.getItem(key)
    const review = changedKey.value
    if (pinned && fingerprint !== pinned) {
      if (review?.key !== key || review.previous !== pinned || review.observed !== fingerprint || !verified.value) {
        changedKey.value = { key, previous: pinned, observed: fingerprint }
        consoleKey.value = ''
        await nextTick()
        document.getElementById('ssh-console-key')?.scrollIntoView({ block: 'center' })
        return
      }
    } else if (review) {
      clearReview()
      throw Error('SSH_KEY_CHANGED')
    }
    const question = [
      review
        ? tr('确认已通过可信控制台核实新指纹？配对成功后仅更新此地址和 SSH 端口的记录。','Verified the new key through a trusted console? Only this host and SSH port will be updated after pairing.')
        : tr('请从可信渠道核对 SSH 主机指纹后再继续。','Verify this SSH host key through a trusted channel before continuing.'),
      address + ':' + ssh, fingerprint, '',
      tr('将部署到','Deploy to') + ' ' + root.value.trim(),
      tr('首次安装仅放行当前 SSH 来源地址访问 Agent 端口','A fresh installation allows the SSH source IP on Agent port') + ' ' + port.value,
      tr('保留已有 ACC 和配置，不启动比赛。现有未用配对码将失效。','Existing ACC and settings are preserved. No race will start. Unused pairing codes expire.')
    ].join('\n')
    const title = review ? tr('确认更换 SSH 主机指纹','Confirm SSH host key change') : tr('确认 SSH 首次部署','Confirm SSH deployment')
    if (!await ask(question,{title})) return
    if (localStorage.getItem(key) !== pinned) throw Error('SSH_KEY_CHANGED')
    stage.value = 'login'
    const events = new Channel<string>()
    events.onmessage = value => { stage.value = value }
    const request = invoke<Profile>('agent_bootstrap',{setup:{
      host:address,sshPort:ssh,username:username.value.trim(),password:password.value,
      root:root.value.trim(),port:port.value,fingerprint
    },events})
    password.value = ''
    const profile = await request
    if (localStorage.getItem(key) === pinned) localStorage.setItem(key, fingerprint)
    useProfile(profile)
  } catch (e) {
    error.value = String(e)
    if (error.value.includes('SSH_KEY_CHANGED')) clearReview()
  }
  finally { password.value = busy.value = stage.value = '' }
}
async function pair() {
  if (busy.value || !canPair.value) return
  busy.value = 'pair'
  error.value = ''
  try {
    const p = await invoke<Profile>('agent_pair', { host: host.value.trim(), port: port.value, bundle: bundle.value.trim() })
    useProfile(p)
  } catch (e) { error.value = String(e) }
  finally { busy.value = bundle.value = '' }
}
</script>

<template>
  <Win11Card>
    <template #title>
      <div class="flex items-center gap-3 flex-wrap">
        <span class="w-8 h-8 rounded-md bg-win11-accent/10 grid place-items-center text-win11-accent">
          <TechIcons name="NetworkIcon" />
        </span>
        <div class="grow">
          <h3 class="text-base font-semibold">{{ tr('添加服务器', 'Add server') }}</h3>
          <p class="text-xs text-win11-text-secondary">{{ tr('配对后，客户端会自动连接所选的 Agent。', 'The app reconnects to your selected Agent automatically.') }}</p>
        </div>
        <Win11Button v-if="current" variant="secondary" :disabled="!!busy" @click="emit('select', current)">
          {{ tr('返回服务器', 'Back to server') }}
        </Win11Button>
        <Win11Select v-else-if="servers.length" class="saved" :options="servers" :disabled="!!busy"
          :placeholder="tr('选择已配对服务器', 'Select a paired server')" @change="emit('select', String($event))" />
      </div>
    </template>

    <fieldset class="setup" :disabled="!!busy">
      <div class="methods">
        <button type="button" :aria-pressed="!manual" @click="manual && toggleSetup()">
          <TechIcons name="RocketIcon" />
          <span><strong>{{ tr('首次部署', 'First deployment') }}</strong>
            <small>{{ tr('通过 SSH 安装专服和 Agent 并自动配对', 'Install ACC and Agent via SSH, then pair automatically') }}</small>
          </span>
        </button>
        <button type="button" :aria-pressed="manual" @click="!manual && toggleSetup()">
          <TechIcons name="GridIcon" />
          <span><strong>{{ tr('已有配对码', 'Use a pairing code') }}</strong>
            <small>{{ tr('直接连接已安装的 Agent', 'Connect directly to an existing Agent') }}</small>
          </span>
        </button>
      </div>

      <div class="fields">
        <div class="name">
          <label for="agent-name">{{ tr('服务器名称', 'Server name') }}</label>
          <Win11Input id="agent-name" v-model="name" :placeholder="tr('选填，默认使用服务器地址', 'Optional, defaults to host')" />
        </div>
        <div class="address">
          <label for="agent-host">{{ tr('服务器地址', 'Host') }}</label>
          <Win11Input id="agent-host" v-model="host" :placeholder="tr('IP 地址或域名', 'IP address or hostname')" autocomplete="off" />
        </div>
        <div>
          <label for="agent-port">{{ tr('Agent 端口', 'Agent port') }}</label>
          <Win11Input id="agent-port" v-model.number="port" type="number" :min="1" :max="65535"
            :error="validPort(port) ? '' : tr('请输入 1–65535', 'Enter 1–65535')" />
        </div>
        <template v-if="!manual">
          <div class="username">
            <label for="agent-user">{{ tr('SSH 用户名', 'SSH username') }}</label>
            <Win11Input id="agent-user" v-model="username" autocomplete="off" />
          </div>
          <div class="password">
            <label for="agent-password">{{ tr('SSH 密码', 'SSH password') }}</label>
            <Win11Input id="agent-password" v-model="password" autocomplete="off" type="password" show-password-toggle
              :placeholder="tr('Windows 管理员密码', 'Windows administrator password')" />
          </div>
          <div>
            <label for="ssh-port">{{ tr('SSH 端口', 'SSH port') }}</label>
            <Win11Input id="ssh-port" v-model.number="sshPort" type="number" :min="1" :max="65535"
              :error="!validPort(sshPort) ? tr('请输入 1–65535', 'Enter 1–65535') : sshPort === port ? tr('与 Agent 端口重复', 'Same as Agent port') : ''" />
          </div>
          <div class="wide">
            <label for="agent-root">{{ tr('ACC 服务器目录', 'ACC server directory') }}</label>
            <Win11Input id="agent-root" v-model="root" />
          </div>
        </template>
        <div v-else class="wide">
          <label for="agent-bundle">{{ tr('一次性配对信息', 'Pairing bundle') }}</label>
          <Win11Input id="agent-bundle" v-model="bundle" type="password" autocomplete="off"
            :placeholder="tr('粘贴管理员提供的完整配对信息', 'Paste the complete bundle from the administrator')" />
        </div>
      </div>
      <Win11Divider class="my-0" />
      <section v-if="changedKey" class="key-review">
        <Win11Alert type="warning" role="alert" :title="tr('SSH 主机指纹已变化，配对成功后才更新记录','SSH host key changed. The saved key is updated only after pairing.')">
          {{ tr('重装系统可能会更换主机密钥。请通过可信控制台在服务器上运行 Check-PitWall.cmd，核对 SSH 主机指纹。无法确认时请取消。','A reinstall can change host keys. Run Check-PitWall.cmd on the server through a trusted console to verify the key. Cancel if unsure.') }}
        </Win11Alert>
        <dl>
          <dt>{{ tr('服务器','Server') }}</dt><dd>{{ host.trim() }} · SSH {{ sshPort }}</dd>
          <dt>{{ tr('已保存','Saved') }}</dt><dd>{{ changedKey.previous }}</dd>
          <dt>{{ tr('本次连接','Received') }}</dt><dd>{{ changedKey.observed }}</dd>
        </dl>
        <label for="ssh-console-key">{{ tr('粘贴服务器控制台显示的完整 SHA256 指纹','Paste the full SHA256 fingerprint from the server console') }}</label>
        <Win11Input id="ssh-console-key" v-model="consoleKey" placeholder="SHA256:…" autocomplete="off"
          :error="consoleKey.trim() && !verified ? tr('指纹不一致，请停止部署并核对地址和端口。','Mismatch. Stop and check the host and port.') : ''" />
      </section>
      <AgentError :error="error" />
      <div class="actions">
        <p v-if="stage" role="status">{{ steps[stage] }}</p>
        <p v-else-if="changedKey" role="status">{{ verified
          ? tr('指纹一致。请重新输入 SSH 密码，确认后部署。','Keys match. Re-enter the SSH password and confirm deployment.')
          : tr('请从服务器控制台复制指纹，勿复制本页的值。','Copy the key from the server console, not this page.') }}</p>
        <p v-else-if="manual">{{ tr('配对信息仅可使用一次，5 分钟内有效。请通过可信渠道获取。', 'Get the single-use bundle from a trusted source. It expires in five minutes.') }}</p>
        <p v-else>{{ tr('已有专服请先停服。核对主机指纹后才会发送密码，客户端不保存密码。', 'Stop ACC first. The password is sent only after host key verification and is never saved.') }}</p>
        <Win11Button v-if="changedKey" variant="secondary" @click="clearReview(); password = ''">{{ tr('取消验证','Cancel verification') }}</Win11Button>
        <Win11Button v-if="manual" :loading="busy === 'pair'" :disabled="!canPair" @click="pair">{{ tr('验证并配对','Verify and pair') }}</Win11Button>
        <Win11Button v-else :loading="busy === 'setup'" :disabled="!canSetup" @click="setup">{{ changedKey ? tr('重新验证并部署','Verify and deploy') : tr('部署并配对','Deploy and pair') }}</Win11Button>
      </div>
    </fieldset>
  </Win11Card>
</template>

<style scoped>
.setup { min-width: 0; display: grid; gap: 20px; }
.saved { max-width: 280px; }
.methods, .fields { display: grid; gap: 16px; }
.methods { grid-template-columns: repeat(2, minmax(0, 1fr)); }
.methods button {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 14px 16px;
  border-radius: 9px;
  text-align: left;
  border: 1px solid var(--win11-border);
  background: var(--win11-control-bg);
  transition: border-color .15s, background .15s;
}
.methods svg { flex: none; }
.methods button:hover { background: var(--win11-control-hover-bg); }
.methods button[aria-pressed=true] {
  border-color: var(--win11-accent);
  background: color-mix(in srgb, var(--win11-accent) 9%, var(--win11-surface));
}
.methods button::after {
  content: '';
  margin-left: auto;
  flex: none;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  border: 1px solid var(--win11-text-secondary);
}
.methods button[aria-pressed=true]::after { border: 5px solid var(--win11-accent); background: white; }
.methods button[aria-pressed=true] svg { color: var(--win11-accent); }
.methods strong { font-weight: var(--weight-emphasis); }
.methods small, .actions p { display: block; color: var(--win11-text-secondary); font-size: var(--type-caption); }
.methods small { margin-top: 3px; }
.fields { grid-template-columns: repeat(2, minmax(0, 1fr)) minmax(130px, .5fr); }
.fields label { display: block; margin-bottom: 6px; }
.wide { grid-column: 1 / -1; }
.key-review { display: grid; gap: 10px; min-width: 0; }
.key-review dl { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 5px 16px; }
.key-review dt { color: var(--win11-text-secondary); }
.key-review dd { font-family: monospace; overflow-wrap: anywhere; }
.actions { display: flex; align-items: center; flex-wrap: wrap; gap: 12px; }
.actions p { flex: 1 1 250px; }
.actions p[role=status] { color: var(--win11-text); }
@container (max-width: 660px) {
  .setup, .fields { gap: 12px; }
  .fields { grid-template-columns: minmax(0, 1fr) minmax(120px, .5fr); }
  .methods button { padding: 10px 12px; }
  .fields > .address, .fields > .password { grid-column: 1; }
  .fields > .name, .fields > .username { grid-column: 1 / -1; }
  .methods { grid-template-columns: 1fr; gap: 8px; }
}
@container (max-width: 430px) {
  .fields { grid-template-columns: minmax(0, 1fr); }
}
</style>
