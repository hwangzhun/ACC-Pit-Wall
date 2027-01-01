<script setup lang="ts">
import { agentStorage } from '../../utils/agentStorage'
import { computed, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { ask } from '../win11/notify'
import { Win11Button, Win11Dialog, Win11Input, Win11Select } from '../win11'
import { tr, type Profile, type Snapshot } from './agentDisplay'
import { bundledAgent, needsUpgrade } from './agentVersion'
import AgentError from './AgentError.vue'

const props = defineProps<{
  profile: Profile
  state?: Snapshot
  locked: boolean
  request: <T>(op: string, input: unknown, receive: (step: string) => void) => Promise<T>
}>()
const emit = defineEmits<{ busy: [value: boolean]; upgraded: [] }>()
const available = computed(() => props.state?.role === 'owner' && needsUpgrade(props.state.agentVersion))
const opened = ref(false),
  step = ref(''),
  error = ref('')
const from = ref('')
const idle = computed(() => props.state?.service === 'stopped')
const busy = computed(() => props.state?.jobs?.some((job) => job.status === 'running'))
const supported = computed(() => props.state?.selfUpdate === true)
const legacy = computed(() => !supported.value && needsUpgrade(props.state?.agentVersion, '1.2.2'))
const username = ref('Administrator'),
  password = ref(''),
  sshPort = ref(22)
const usePassword = ref(false)
const keys = ref<string[]>([])
const selectedKey = ref('')
const loadingKeys = ref(false)
const refresh = ref(0)
const keyMode = computed(
  () => opened.value && available.value && legacy.value && idle.value && !busy.value && !usePassword.value,
)
watch([keyMode, refresh], async ([enabled], _, onCleanup) => {
  let cancelled = false
  onCleanup(() => {
    cancelled = true
  })
  selectedKey.value = ''
  keys.value = []
  loadingKeys.value = enabled
  if (!enabled) return
  error.value = ''
  try {
    const found = await invoke<string[]>('agent_ssh_keys')
    if (cancelled) return
    keys.value = found
    if (found.length === 1) selectedKey.value = found[0]
  } catch {
    // An unavailable ssh-agent and an empty key list have the same recovery.
    if (!cancelled) keys.value = []
  } finally {
    if (!cancelled) loadingKeys.value = false
  }
})
function switchAuth() {
  password.value = error.value = ''
  usePassword.value = !usePassword.value
}
const authReady = computed(() =>
  usePassword.value ? !!password.value : keys.value.includes(selectedKey.value),
)
const validPort = computed(
  () =>
    Number.isInteger(sshPort.value) &&
    sshPort.value > 0 &&
    sshPort.value <= 65535 &&
    sshPort.value !== props.profile.port,
)
const canStart = computed(
  () =>
    available.value &&
    (supported.value || (legacy.value && validPort.value && !!username.value.trim() && authReady.value)) &&
    idle.value &&
    !busy.value &&
    !props.locked &&
    from.value === props.state?.agentVersion &&
    !step.value,
)
const status = computed(() => {
  if (step.value === 'identity') return tr('正在核对 SSH 主机指纹…', 'Checking the SSH host key…')
  if (step.value === 'install')
    return tr(
      '正在备份数据并切换 Agent，连接会短暂中断…',
      'Backing up data and restarting the Agent. A brief disconnect is expected.',
    )
  if (step.value === 'verify')
    return tr('等待 Agent 重启并核对版本…', 'Waiting for the Agent to restart and verifying its version…')
  if (step.value === 'upload') return tr('正在发送签名更新包…', 'Sending the signed update…')
  return tr('正在检查服务器状态和赛事总监权限…', 'Checking server status and Race Director access…')
})
watch(opened, (value) => {
  password.value = error.value = ''
  usePassword.value = false
  if (value) from.value = props.state?.agentVersion || ''
})
watch(available, (value) => {
  if (!value && !step.value && !error.value) opened.value = false
})

watch([legacy, idle, busy], () => {
  if (!step.value) {
    password.value = ''
    usePassword.value = false
  }
})

async function upgrade() {
  if (!canStart.value) return
  emit('busy', true)
  error.value = ''
  const migrate = legacy.value
  const host = props.profile.host,
    port = sshPort.value
  const key = 'pitwall.ssh.identity.' + JSON.stringify([host.toLowerCase(), port])
  let fingerprint = ''
  try {
    if (migrate) {
      const selected = selectedKey.value
      step.value = 'identity'
      fingerprint = await invoke<string>('agent_ssh_identity', { host, port })
      const pinned = agentStorage().getItem(key)
      if (!fingerprint || (pinned && pinned !== fingerprint)) throw Error('SSH_KEY_CHANGED')
      if (
        !(await ask(
          [
            host + ':' + port + '  ·  ' + from.value + ' → ' + bundledAgent,
            tr('请通过可信渠道核对 SSH 主机指纹。', 'Verify this SSH host key through a trusted channel.'),
            fingerprint,
            '',
            tr(
              '确认后将备份数据并重启 Agent。保留原有配对和赛事配置。',
              'This will back up data and restart the Agent. Pairings and race settings are preserved.',
            ),
          ].join('\n'),
          {
            title: tr('确认一次性 SSH 升级', 'Confirm one-time SSH upgrade'),
            confirmText: tr('开始升级', 'Start upgrade'),
          },
        ))
      )
        return
      if (
        !available.value ||
        !legacy.value ||
        !authReady.value ||
        selected !== selectedKey.value ||
        !idle.value ||
        busy.value ||
        props.state?.agentVersion !== from.value ||
        props.profile.host !== host
      )
        throw Error('UPDATE_MODE')
    }
    step.value = 'check'
    const result = props.request<string>(
      migrate ? 'migrate' : 'upgrade',
      migrate
        ? {
            from: from.value,
            sshPort: port,
            username: username.value.trim(),
            auth: usePassword.value ? { password: password.value } : { key: selectedKey.value },
            fingerprint,
          }
        : { from: from.value },
      (value) => {
        step.value = value
      },
    )
    password.value = ''
    if ((await result) !== bundledAgent) throw Error('UPGRADE_STATUS')
    if (migrate) agentStorage().setItem(key, fingerprint)
    opened.value = false
    emit('upgraded')
  } catch (e) {
    error.value = String(e)
  } finally {
    password.value = step.value = ''
    emit('busy', false)
  }
}
</script>

<template>
  <Win11Button v-if="available" variant="secondary" :disabled="locked" @click="opened = true">
    <svg
      width="16"
      height="16"
      viewBox="0 0 24 24"
      stroke="currentColor"
      fill="none"
      stroke-width="1.8"
      aria-hidden="true"
    >
      <path d="M12 16V4m-6 6 6-6 6 6M4 15v5h16v-5" />
    </svg>
    {{ tr('升级 Agent', 'Upgrade Agent') }}
  </Win11Button>
  <Win11Dialog
    v-model="opened"
    :title="tr('升级 Agent', 'Upgrade Agent')"
    :show-close="!step"
    :close-on-click-modal="false"
    :close-on-press-escape="!step"
  >
    <div class="upgrade">
      <div class="version">
        <strong>{{ profile.name }}</strong
        ><span
          >{{ from }} → <b>{{ bundledAgent }}</b></span
        >
      </div>
      <p v-if="step" role="status">{{ status }}</p>
      <p v-else-if="!idle && available">
        {{
          tr(
            '请等待赛事结束，停止 ACC Server 后再升级。',
            'Wait for the race to finish and stop ACC Server before upgrading.',
          )
        }}
      </p>
      <p v-else-if="busy">{{ tr('请等待服务器任务完成。', 'Wait for server tasks to finish.') }}</p>
      <template v-else-if="available && legacy">
        <p>
          {{
            tr(
              '旧版 Agent 需通过 SSH 升级一次。升级后将使用已配对的 Agent 连接。',
              'This older Agent needs one SSH upgrade. Future updates use the paired Agent without a password.',
            )
          }}
        </p>
        <div class="ssh-fields">
          <div>
            <label for="upgrade-user">{{ tr('SSH 管理员账号', 'SSH administrator') }}</label>
            <Win11Input id="upgrade-user" v-model="username" autocomplete="off" />
          </div>
          <div>
            <label for="upgrade-port">{{ tr('SSH 端口', 'SSH port') }}</label>
            <Win11Input id="upgrade-port" v-model.number="sshPort" type="number" :min="1" :max="65535" />
          </div>
        </div>
        <p v-if="!validPort" class="win11-error">
          {{
            tr(
              '请输入 1–65535 的端口，须与 Agent 端口不同。',
              'Use a port from 1 to 65535, different from the Agent port.',
            )
          }}
        </p>
        <div v-if="usePassword">
          <label for="upgrade-password">{{ tr('SSH 密码', 'SSH password') }}</label>
          <Win11Input
            id="upgrade-password"
            v-model="password"
            type="password"
            autocomplete="off"
            show-password-toggle
            :hint="
              tr('密码仅用于本次升级，不会保存。', 'Used only for this upgrade. The password is never saved.')
            "
          />
        </div>
        <div v-else class="key-choice">
          <p v-if="loadingKeys">{{ tr('正在读取本机 SSH 密钥…', 'Checking local SSH keys…') }}</p>
          <p v-else-if="!keys.length">
            {{
              tr(
                '未找到可用密钥。请将服务器已授权的密钥加载到本机 ssh-agent。',
                'No keys found. Load a key authorized by the server into your local ssh-agent.',
              )
            }}
          </p>
          <template v-else>
            <span>{{ tr('本机 SSH 密钥', 'Local SSH key') }}</span>
            <code v-if="keys.length === 1">{{ selectedKey }}</code>
            <Win11Select
              v-else
              v-model="selectedKey"
              :options="keys.map((key) => ({ value: key, label: key }))"
              :placeholder="tr('选择服务器已授权的密钥', 'Select an authorized key')"
            />
          </template>
        </div>
        <div class="auth-actions">
          <button v-if="!usePassword" type="button" :disabled="loadingKeys" @click="refresh++">
            {{ tr('刷新密钥', 'Refresh keys') }}
          </button>
          <button type="button" @click="switchAuth">
            {{
              usePassword
                ? tr('使用 SSH 密钥', 'Use SSH key')
                : tr('仅本次使用密码', 'Use a password this time')
            }}
          </button>
        </div>
      </template>
      <p v-else-if="available && !supported">
        {{
          tr(
            '服务器未报告自升级能力，请重新连接并检查 Agent。',
            'Self-update is unavailable. Reconnect and check the Agent.',
          )
        }}
      </p>
      <p v-else-if="available">
        {{
          tr(
            '通过当前配对连接发送更新包。服务器将验证签名、备份数据并重启 Agent。原有配对和赛事配置会保留。',
            'The paired connection will send the update. The server verifies its signature, backs up data and restarts the Agent. Pairings and race settings are preserved.',
          )
        }}
      </p>
      <AgentError :error="error" />
    </div>
    <template #footer>
      <Win11Button variant="secondary" :disabled="!!step" @click="opened = false">{{
        tr('关闭', 'Close')
      }}</Win11Button>
      <Win11Button
        v-if="(idle && available && (legacy || supported) && !busy) || step"
        :disabled="!canStart"
        :loading="!!step"
        @click="upgrade"
      >
        {{ legacy ? tr('核对并升级', 'Review upgrade') : tr('开始升级', 'Start upgrade') }}
      </Win11Button>
    </template>
  </Win11Dialog>
</template>

<style scoped>
.upgrade {
  display: grid;
  gap: 16px;
}
.version {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 12px;
  background: var(--win11-control-bg);
  border-radius: 8px;
  padding: 12px;
  overflow-wrap: anywhere;
}
.version b {
  color: var(--win11-accent);
}
.ssh-fields {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 108px;
  gap: 12px;
}
.key-choice {
  display: grid;
  gap: 6px;
  min-width: 0;
}
.key-choice code,
.key-choice :deep(.win11-select-option),
.key-choice :deep(.win11-select-trigger span) {
  font-family: monospace;
  font-size: 12px;
  white-space: normal;
  overflow-wrap: anywhere;
}
.auth-actions {
  display: flex;
  gap: 18px;
  flex-wrap: wrap;
  color: var(--win11-accent);
}
.auth-actions button:hover {
  text-decoration: underline;
}
label {
  display: block;
  margin-bottom: 6px;
}
p {
  line-height: 1.6;
  color: var(--win11-text-secondary);
}
</style>
