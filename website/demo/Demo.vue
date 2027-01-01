<script setup>
import {
  computed,
  ref,
  watch,
  inject,
  nextTick,
  onMounted,
  onUnmounted,
} from 'vue'
import Home from '../../src/views/Home.vue'
import Win11Notify from '../../src/components/win11/Win11Notify.vue'
import Win11Confirm from '../../src/components/win11/Win11Confirm.vue'
import { ask } from '../../src/components/win11/notify'
import { currentLanguage, tr } from '../../src/i18n'
import { agentBanner } from '../../src/composables/agentSession'
import { example } from './samples'
import { sections, sectionAt, demoPath } from './pages.mjs'
import Icon from '../Icon.vue'

const releases = __APP_REPO_URL__ + '/releases'
const data = example()
const active = ref(sectionAt(location.pathname)?.id || 'event')
const section = computed(() => sections.find((s) => s.id === active.value))
const copy = computed(() => section.value[currentLanguage.value])
const step = computed(() => sections.indexOf(section.value))
const next = computed(() => sections[step.value + 1])
const menu = ref(false)
const trigger = ref()
const tips = inject('tips')
const open = ref(true)
const detail = ref('')
const extra = computed(() => ({
  password: tr(
    '只用示例密码。JSON 预览默认隐藏密码，复制原文和下载文件会包含填写的值。',
    'Use dummy passwords only. The JSON preview masks them, but copying the original or downloading it includes the values.',
  ),
  pit: tr(
    '先设进站次数，再看下方的换胎、加油和换人要求。进站窗口可以限定车手何时进站。',
    'Set the stop count first. Review tyre, fuel and swap requirements below, then use the pit window to limit when drivers can stop.',
  ),
  crew: tr(
    '每车人数会影响换人规则和所需连接数。试着切换到车手列表，对照实际阵容。',
    'Crew size affects driver swaps and connection capacity. Check it against the lineups in the entry list.',
  ),
  slots: tr(
    '车位是参赛车辆上限。连接数还要为轮换车手和观众留出空间。',
    'Grid slots limit cars. Leave extra connections for co-drivers and spectators.',
  ),
  session: tr(
    '新阶段已加到赛程末尾。选择类型、星期和开始时间，再设置实际时长。时间倍率控制游戏内时间流速。',
    'A session was added at the end. Choose the type, day, start and duration. The multiplier controls the in-game clock.',
  ),
  driver: tr(
    '点击车手姓名可以修改资料。耐力赛中，还可以在同一车组添加轮换车手。',
    'Click a driver name to edit it. For endurance races, add co-drivers to the same car.',
  ),
  weather: tr(
    '气温、云量和降雨会写入 event.json。试着改变天气，再打开 JSON 预览核对。',
    'Temperature, clouds and rain are stored in event.json. Change the weather and check the JSON preview.',
  ),
  online: tr(
    '模拟连接成功。先部署配置，再启动服务器。运行期间提交的改动可以暂存，重启后生效。',
    'Connected to the simulator. Deploy your settings and start the server. Stage changes during a race and restart to apply them.',
  ),
  preset: tr(
    '选择另一套预设试试。已修改的配置可以先另存，刷新或离开体验页会清空这些改动。',
    'Try another preset. You can save changes first. Reloading or leaving the demo clears them.',
  ),
}))
function show(key = '') {
  detail.value = key
  open.value = true
}
function disableTips() {
  tips.value = false
  open.value = false
}
function toggleHelp() {
  menu.value = false
  if (!tips.value) tips.value = true
  if (open.value) open.value = false
  else show()
}
function onScroll(event) {
  if (event.target.matches('.win11-content') && event.target.scrollTop > 0)
    open.value = false
}
function click(event) {
  const target = event.target
  if (target.closest('.demo-bar,.demo-tip,.demo-scrim')) return
  if (target.closest('.win11-sidebar-item')) {
    menu.value = false
    if (tips.value) show()
    return
  }
  open.value = false
  if (
    target.closest(
      '.win11-sidebar-footer :is(.workspace-actions button, .manage-link, .win11-select-option)',
    )
  )
    menu.value = false
  if (!tips.value) return
  if (target.closest('#password,#adminPassword,#spectatorPassword'))
    show('password')
  else if (target.closest('#stops,#pit-window')) show('pit')
  else if (
    target.closest('#maxDriversCount,#driverStintTimeSec,#maxTotalDrivingTime')
  )
    show('crew')
  else if (target.closest('#maxCarSlots,#maxConnections')) show('slots')
  else if (target.closest('.event-form .section-heading button'))
    show('session')
  else if (target.closest('.event-form .weather-controls')) show('weather')
  else if (target.closest('.win11-driver-expand-btn:not(:has(.expanded))'))
    show('driver')
  else if (
    target.closest('.preset-workspace .win11-select-trigger') &&
    !menu.value
  )
    show('preset')
}
watch(
  () => agentBanner.value.status,
  (status) => {
    if (status === 'online' && active.value === 'deploy' && tips.value)
      show('online')
  },
)

function syncPage() {
  const en = currentLanguage.value === 'en'
  const path = demoPath(active.value, en)
  if (path !== location.pathname) {
    const sameRoute =
      sectionAt(location.pathname) === section.value &&
      location.pathname.startsWith('/en/') === en
    if (sameRoute) history.replaceState(null, '', path + location.search)
    else history.pushState(null, '', path + location.search)
  }
  const title =
    copy.value.title + tr(' – ACC Pitwall 抢先体验', ' – ACC Pitwall Demo')
  for (const meta of document.querySelectorAll(
    'meta[name=description],meta[property="og:description"],meta[name="twitter:description"]',
  ))
    meta.content = copy.value.tip
  for (const meta of document.querySelectorAll(
    'meta[property="og:title"],meta[name="twitter:title"]',
  ))
    meta.content = title
  const canonical = document.querySelector('link[rel=canonical]')
  if (canonical) {
    canonical.href = new URL(path, canonical.href)
    document.querySelector('meta[property="og:url"]').content = canonical.href
  }
  for (const link of document.querySelectorAll('link[hreflang]')) {
    const newPath = demoPath(active.value, link.hreflang === 'en')
    link.href = canonical ? new URL(newPath, canonical.href) : newPath
  }
  document.title = title
  const schema = document.querySelector('script[type="application/ld+json"]')
  const data = JSON.parse(schema.textContent)
  data.description = copy.value.tip
  data.inLanguage = en ? 'en' : 'zh-CN'
  if (canonical) data.url = canonical.href
  schema.textContent = JSON.stringify(data)
}
function back() {
  const route = sectionAt(location.pathname)
  if (!route) return
  active.value = route.id
  currentLanguage.value = location.pathname.startsWith('/en/') ? 'en' : 'zh'
  menu.value = false
}
watch([active, currentLanguage], syncPage, { flush: 'post' })
watch(active, () => {
  menu.value = false
  if (tips.value) show()
  document.querySelector('.win11-content').scrollTop = 0
  nextTick(() =>
    document
      .querySelector('.win11-sidebar-item.active')
      ?.scrollIntoView({ block: 'nearest' }),
  )
})
function escape(event) {
  if (event.key !== 'Escape' || document.querySelector('[role="dialog"]'))
    return
  if (menu.value) {
    menu.value = false
    trigger.value.focus()
  } else open.value = false
}
async function reset() {
  if (
    await ask(
      tr(
        '恢复初始赛程？本页改动、自建预设和模拟部署都会清空。',
        'Restore this sample? Edits, custom presets and simulated deployments will be cleared.',
      ),
      { confirmText: tr('重置', 'Reset') },
    )
  )
    location.reload()
}
onMounted(() => {
  syncPage()
  window.addEventListener('popstate', back)
  window.addEventListener('keydown', escape)
})
onUnmounted(() => {
  window.removeEventListener('popstate', back)
  window.removeEventListener('keydown', escape)
})
</script>

<template>
  <h1 class="sr-only">
    {{ copy.title }} · ACC Pitwall {{ tr('抢先体验', 'Demo') }}
  </h1>
  <Home
    v-model:active-tab="active"
    :initial-configs="data"
    :class="{ 'menu-open': menu }"
    @click.capture="click"
    @scroll.capture="onScroll"
  >
    <template #titlebar>
      <header class="demo-bar">
        <button
          class="demo-menu"
          ref="trigger"
          :aria-expanded="menu"
          :aria-label="tr('功能菜单', 'Menu')"
          @click="menu = !menu"
        >
          <svg viewBox="0 0 24 24"><path d="M3 5h18M3 12h18M3 19h18" /></svg>
        </button>
        <a
          class="demo-brand"
          :href="tr('/', '/en/')"
          :aria-label="tr('返回官网', 'Back to website')"
        >
          <svg viewBox="0 0 24 24"><path d="m14 6-6 6 6 6" /></svg>
          <img src="/logo.svg" alt="" width="26" height="26" /><b
            >ACC Pitwall</b
          >
        </a>
        <strong class="demo-badge">DEMO</strong>
        <span class="demo-warning">{{
          tr(
            '模拟环境 · 刷新后重置 · 请勿输入真实密码',
            'Simulation · Reload resets changes · Use dummy data only',
          )
        }}</span>
        <button
          class="demo-help"
          :aria-pressed="open"
          @click="toggleHelp"
          :aria-label="tr('操作提示', 'Tips')"
        >
          <svg viewBox="0 0 24 24">
            <circle cx="12" cy="12" r="9" />
            <path d="M9 9a3 3 0 1 1 4 2.8c-1 .4-1 1-1 2M12 17h.01" />
          </svg>
          <span>{{ tr('操作提示', 'Tips') }}</span>
        </button>
        <button
          class="demo-reset"
          @click="reset"
          :aria-label="tr('重置体验', 'Reset demo')"
        >
          <svg viewBox="0 0 24 24">
            <path d="M3 4v6h6M4 9a8.5 8.5 0 1 1 1 8" /></svg
          ><span>{{ tr('重置', 'Reset') }}</span>
        </button>
        <a
          class="demo-download"
          :href="releases"
          target="_blank"
          rel="noopener"
        >
          {{ tr('下载', 'Get app') }}<Icon name="arrow-up-right" />
        </a>
      </header>
      <button
        v-if="menu"
        class="demo-scrim"
        :aria-label="tr('关闭菜单', 'Close menu')"
        @click="menu = false"
      ></button>
    </template>
  </Home>
  <Transition name="tip">
    <aside
      v-if="open && !menu"
      class="demo-tip"
      :key="active + detail"
      role="status"
    >
      <header>
        <Icon name="flag" />
        <strong>{{ copy.title }}</strong>
        <small
          >{{ String(step + 1).padStart(2, '0') }} /
          {{ sections.length }}</small
        >
        <button
          class="demo-close"
          :aria-label="tr('关闭提示', 'Close tip')"
          @click="open = false"
        >
          ×
        </button>
      </header>
      <p>{{ extra[detail] || copy.tip }}</p>
      <footer>
        <button @click="disableTips">
          {{ tr('关闭自动提示', 'Turn off tips') }}
        </button>
        <button v-if="next" class="demo-next" @click="active = next.id">
          {{ next[currentLanguage].title }} →
        </button>
        <button v-else class="demo-next" @click="open = false">
          {{ tr('完成体验', 'Finish tour') }} ✓
        </button>
      </footer>
    </aside>
  </Transition>
  <Win11Notify />
  <Win11Confirm />
</template>
