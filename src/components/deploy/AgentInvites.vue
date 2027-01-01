<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { ask } from '../win11/notify'
import { Win11Button, Win11Input, Win11Select, Win11Tag } from '../win11'
import { label, roleDescription, tr, type Profile } from './agentDisplay'
import { shareInvite } from './agentInvite'
import AgentError from './AgentError.vue'

interface Invite {
  id: string; name: string; role: string; active: boolean; revoked: boolean; paused: boolean
  expires: number | null; quota: number | null; uses: number; devices: number; lastUsed: number | null
}
const props = defineProps<{ profile: Profile; request: <T>(op: string, input: unknown) => Promise<T> }>()
const emit = defineEmits<{ changed: [] }>()
const creating = ref(false)
const expanded = ref('')
const invites = ref<Invite[]>([])
const name = ref(''), role = ref('viewer'), ttl = ref(0), quota = ref(0)
const busy = ref(false), notice = ref<string | (()=>string)>(''), error = ref('')
let disposed = false
onUnmounted(() => { disposed = true })
onMounted(() => run('list'))

function status(i: Invite) {
  if (i.revoked) return tr('已撤销','Revoked')
  if (i.quota && i.uses >= i.quota) return tr('次数已用完','Exhausted')
  if (i.paused) return tr('已暂停','Paused')
  return i.active ? tr('有效','Active') : tr('已过期','Expired')
}
async function run(action: string, item?: Invite) {
  if (busy.value) return
  busy.value = true
  notice.value = error.value = ''
  try {
    const confirm = {
      rotate: tr('更换后旧邀请立即失效，已配对设备、有效期和用量保持不变。','Replace the code? Devices, expiration and usage stay unchanged.'),
      revoke: tr('永久撤销邀请？已配对设备仍可访问。','Permanently revoke this invitation? Existing devices retain access.'),
      revokeDevices: tr('永久撤销此邀请及关联设备的访问权限？赛事总监的设备将保留访问权限。','Revoke this invitation and access for linked devices? Race Director devices will keep access.'),
      create: role.value === 'admin' ? tr('确认授予赛车工程师权限？','Grant Race Engineer access?') + '\n' + roleDescription(role.value) : ''
    }[action]
    if (confirm && !await ask((item?.name ?? name.value) + '\n' + confirm, { title:label('invite.' + action), confirmText:label('invite.' + action), type:action.startsWith('revoke') ? 'error' : 'warning' })) return
    if (disposed) return
    if (action !== 'list') {
      const input = item ? { action, id: item.id } : { action, name: name.value.trim(), role: role.value, ttl: ttl.value, quota: quota.value }
      const result = await props.request<{code?: string}>('invite', input)
      if (disposed) return
      if (action === 'copy' && result.code) {
        try {
          await navigator.clipboard.writeText(shareInvite(props.profile, result.code))
          notice.value = () => tr('邀请已复制，请通过私密渠道发送。','Invitation copied. Share privately.')
        } catch {
          error.value = tr('无法写入剪贴板，请允许复制后重试。','Allow clipboard access and retry.')
        }
      } else if (action === 'create') {
        creating.value = false
        name.value = ''
        role.value = 'viewer'
        ttl.value = quota.value = 0
        notice.value = () => tr('已创建，点击「复制邀请」即可分享。','Created. Select Copy invite to share.')
      } else notice.value = () => label('invite.' + action) + ' · ' + tr('已完成','Done')
      emit('changed')
    }
    invites.value = await props.request<Invite[]>('invites', null)
  } catch (e) { error.value = String(e) }
  finally { busy.value = false }
}
</script>

<template>
  <section class="access-block">
    <header class="access-heading">
      <h4>{{ tr('共享邀请','Shared invitations') }} <span>{{ invites.length }}</span></h4>
      <div class="line">
        <Win11Button variant="ghost" size="small" :disabled="busy" @click="run('list')">{{ tr('刷新邀请','Refresh invites') }}</Win11Button>
        <Win11Button v-if="!creating" size="small" :disabled="busy" @click="creating = true">{{ tr('新建邀请','New invite') }}</Win11Button>
      </div>
    </header>
    <form v-if="creating" class="composer" @submit.prevent="name.trim() && run('create')">
      <div class="fields">
      <label>{{ tr('邀请名称','Invitation name') }}<Win11Input id="invite-name" v-model="name" :maxlength="64" :placeholder="tr('例如，车队成员','e.g. Team')" /></label>
      <label>{{ tr('角色','Role') }}<Win11Select v-model="role" :options="['viewer','admin'].map(value => ({ value, label: label(value) }))" /></label>
      <label>{{ tr('有效期','Expires') }}<Win11Select v-model="ttl" :options="[{value:0,label:tr('永久','Never')},...[1,7,30].map(n=>({value:n*86400,label:n+tr(' 天',n===1?' day':' days')}))]" /></label>
      <label>{{ tr('配对次数','Pairings') }}<Win11Select v-model="quota" :options="[{value:0,label:tr('不限次数','Unlimited')},...[1,5,10,50].map(value=>({value,label:String(value)}))]" /></label>
      </div>
      <div class="line">
        <div class="invite-help">
          <p aria-live="polite">{{ roleDescription(role) }}</p>
          <p>{{ tr('持有邀请的人均可配对，请通过私密渠道分享。','Anyone with this invitation can pair. Share it privately.') }}</p>
        </div>
        <Win11Button variant="secondary" :disabled="busy" @click="creating = false">{{ tr('取消','Cancel') }}</Win11Button>
        <Win11Button type="submit" :disabled="busy || !name.trim()">{{ tr('创建邀请','Create invite') }}</Win11Button>
      </div>
    </form>
    <p v-if="notice" role="status">{{typeof notice==='function'?notice():notice}}</p>
    <AgentError :error="error" />
    <p v-if="!invites.length && !creating && !busy && !error" class="empty">{{ tr('暂无共享邀请。新建邀请后，可让其他人直接配对。','Create an invitation to let others pair directly.') }}</p>
    <div v-if="invites.length" class="access-list">
      <article v-for="i in invites" :key="i.id" class="access-row">
        <div class="info">
          <div class="line">
            <strong>{{ i.name }}</strong>
            <Win11Tag size="small" :type="i.active ? 'success' : i.paused && !i.revoked ? 'warning' : 'info'">{{ status(i) }}</Win11Tag>
          </div>
          <p>{{ label(i.role) }} · {{ i.expires ? new Date(i.expires*1000).toLocaleString(tr('zh-CN','en-US')) + tr(' 到期',' expiry') : tr('永久','No expiry') }}
            · {{ tr('已配对','Pairings') }} {{ i.uses }} / {{ i.quota || tr('不限','Unlimited') }}</p>
        </div>
        <div class="line tools">
          <Win11Button v-if="i.active" variant="secondary" size="small" :disabled="busy" @click="run('copy',i)">{{ tr('复制邀请','Copy invite') }}</Win11Button>
          <Win11Button variant="ghost" size="small" :aria-expanded="expanded === i.id" @click="expanded = expanded === i.id ? '' : i.id">
            {{ expanded === i.id ? tr('收起','Collapse') : tr('管理','Manage') }}
          </Win11Button>
        </div>
        <div v-if="expanded === i.id" class="management">
          <p class="select-text">ID · <code>{{ i.id }}</code>
            <template v-if="i.lastUsed"> · {{ tr('最近使用','Last used') }} {{ new Date(i.lastUsed*1000).toLocaleString(tr('zh-CN','en-US')) }}</template>
          </p>
          <div v-if="!i.revoked || i.devices" class="line">
            <template v-if="!i.revoked && (i.active || i.paused)">
              <Win11Button variant="secondary" size="small" :disabled="busy" @click="run(i.paused?'resume':'pause',i)">{{ i.paused ? tr('恢复','Resume') : tr('暂停','Pause') }}</Win11Button>
              <Win11Button variant="secondary" size="small" :disabled="busy" @click="run('rotate',i)">{{ tr('更换邀请码','Rotate code') }}</Win11Button>
            </template>
            <Win11Button v-if="!i.revoked" variant="secondary" size="small" :disabled="busy" @click="run('revoke',i)">{{ tr('撤销邀请','Revoke invite') }}</Win11Button>
            <Win11Button v-if="i.devices" variant="danger" size="small" :disabled="busy" @click="run('revokeDevices',i)">{{ tr('连同设备撤销','Revoke with devices') }} ({{ i.devices }})</Win11Button>
          </div>
        </div>
      </article>
    </div>
  </section>
</template>

<style scoped src="./agentAccess.css"></style>
<style scoped>
.line { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.composer, .empty { border-radius: 8px; padding: 16px; background: var(--win11-bg); }
.composer { margin-bottom: 12px; }
.fields { display: grid; gap: 12px; grid-template-columns: 1.4fr minmax(150px, 1.2fr) 1fr 1fr; margin-bottom: 14px; }
label { display: grid; gap: 6px; min-width: 0; }
p, label { color: var(--win11-text-secondary); font-size: var(--type-caption); }
.invite-help { flex: 1 1 260px; line-height: 1.6; }
.invite-help p:first-child { color: var(--win11-text); }
.info { flex: 1 1 220px; min-width: 0; }
.info p { margin-top: 5px; }
.tools { margin-left: auto; }
.management { flex-basis: 100%; padding-top: 12px; border-top: 1px dashed var(--win11-border); }
.management .line { margin-top: 10px; }
p[role=status] { color: var(--win11-accent); margin-bottom: 10px; }
@container (max-width: 720px) { .fields { grid-template-columns: repeat(2,minmax(0,1fr)); } }
@container (max-width: 380px) { .fields { grid-template-columns: 1fr; } }
</style>
