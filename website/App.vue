<script setup>
import { demoPath } from './demo/pages.mjs'
import { track } from './analytics'
import { useMotion } from './motion'
import Icon from './Icon.vue'
import RaceWeekend from './RaceWeekend.vue'
import { computed, ref } from 'vue'

useMotion()
const appVersion = __APP_VERSION__
const repo = 'https://github.com/hwangzhun/ACC-Pit-Wall'
const { en } = defineProps({ en: Boolean })
const t = (zh, english) => (en ? english : zh)
const features = computed(() => [
  [
    2,
    t('赛事配置', 'Event setup'),
    t(
      '选择赛道，设置气温、降雨和时间倍率。按顺序安排练习、排位和正赛，再把整套设置保存为预设。',
      'Pick a track, set the weather and time multiplier, then schedule practice, qualifying and the race. Save the weekend as a reusable preset.',
    ),
  ],
  [
    5,
    t('车手与车队', 'Entry list'),
    t(
      '从 CSV 批量导入报名名单，按队名自动编组。也可以逐个添加车手，核对车号和车型。',
      'Import a CSV to group drivers by team name, or add entries individually and check car numbers and models.',
    ),
  ],
  [
    6,
    t('性能平衡 · BoP', 'Balance of Performance'),
    t(
      '导入 LFM 的 BoP 数据，或按赛道和车型手动调整配重与进气限制。',
      'Import LFM BoP data or adjust ballast and restrictors for each car and circuit.',
    ),
  ],
  [
    8,
    t('JSON 预览', 'JSON preview'),
    t(
      '在部署前逐份检查生成的 JSON 文件，确认服务器设置、赛事规则和参赛名单。',
      'Review the generated JSON files before deployment to verify server settings, race rules and driver entries.',
    ),
  ],
  [
    7,
    t('远程部署', 'Remote deployment'),
    t(
      '首次通过 SSH 安装并配对 Agent。之后可同步配置、启停服务器并下载比赛成绩。',
      'Install and pair the Agent over SSH once. Then use the Agent to sync settings, start or stop the server and download race results.',
    ),
  ],
])
const benefits = computed(() => [
  [
    'calendar-days',
    t('下一站，沿用上场规则', 'Reuse your race rules'),
    t(
      '把联赛规则存成预设。下一站换条赛道，原来的辅助限制和进站要求都能保留。',
      'Save league rules as a preset. Change circuits for the next round and keep your assist limits and pit requirements.',
    ),
  ],
  [
    'users',
    t('报名表直接变成发车名单', 'From sign-ups to the grid'),
    t(
      '把报名表整理成 CSV，按队名自动编组。多人共用一辆车，也能逐队核对。',
      'Import your CSV and group drivers by team name. Check each shared car and its driver lineup before race day.',
    ),
  ],
  [
    'braces',
    t('开赛前，检查最后一遍', 'One last check before lights out'),
    t(
      '用表单编辑七份核心配置，查看生成的 JSON，确认赛程、车型和参赛名单。',
      'Edit seven core configuration files through forms, then review the generated JSON for sessions, car models and entries.',
    ),
  ],
])
const index = ref(0)
const featurePages = ['event', 'entryList', 'bop', 'preview', 'deploy']
const active = computed(() => features.value[index.value])
const screenshot = computed(
  () => '/' + t('zh', 'en') + active.value[0] + '.webp?v=' + appVersion,
)
const dialog = ref(null)
const featureNames = ['event', 'entrylist', 'bop', 'json', 'deploy']
function choose(n, method) {
  if (index.value === n) return
  index.value = n
  track('feature-select', { feature: featureNames[n], method })
}
function step(n, method = 'arrow') {
  choose(
    (index.value + n + features.value.length) % features.value.length,
    method,
  )
}
let touch
function begin(event) {
  touch = event.touches.length === 1 ? event.touches[0] : null
}
function finish(event) {
  if (!touch) return
  const end = event.changedTouches[0]
  const dx = end.clientX - touch.clientX
  const dy = end.clientY - touch.clientY
  touch = null
  if (Math.abs(dx) > 48 && Math.abs(dx) > 1.6 * Math.abs(dy)) {
    if (event.cancelable) event.preventDefault()
    step(dx < 0 ? 1 : -1, 'swipe')
  }
}
function preview() {
  dialog.value.showModal()
  track('screenshot-open', { feature: featureNames[index.value] })
}
function outbound(event) {
  const link = event.target.closest('a')
  if (!link?.href.startsWith(repo)) return
  const placement = link.closest('nav')
    ? 'nav'
    : link.closest('.hero')
      ? 'hero'
      : 'community'
  if (link.href.endsWith('/releases')) track('download-click', { placement })
  else
    track('project-link', {
      placement,
      destination: link.href.slice(repo.length) || 'repo',
    })
}
</script>

<template>
  <div class="lap-progress" aria-hidden="true"><div></div></div>
  <header id="top" @click="outbound">
    <nav class="wrap">
      <a href="#top"
        ><img
          src="/logo-horizontal-black.svg"
          width="136"
          height="41"
          alt="ACC Pitwall"
      /></a>
      <a href="#features">{{ t('功能展示', 'Features') }}</a>
      <a class="extra" href="#weekend">{{ t('赛程示例', 'Schedules') }}</a>
      <a class="extra" href="#community">{{ t('开源项目', 'Open source') }}</a>
      <a :href="repo"><Icon name="github" />GitHub</a>
      <a
        class="language"
        :href="t('/en/', '/')"
        :hreflang="t('en', 'zh-CN')"
        @click="track('language-change', { locale: t('en', 'zh') })"
        :aria-label="t('Switch to English', '切换到中文')"
      >
        <svg viewBox="0 0 24 24">
          <circle cx="12" cy="12" r="10" />
          <ellipse cx="12" cy="12" rx="4" ry="10" />
          <path d="M2 12h20" />
        </svg>
        {{ t('EN', '中文') }}
      </a>
    </nav>
  </header>
  <main @click="outbound">
    <section class="hero">
      <div class="wrap">
        <small><i></i> ASSETTO CORSA COMPETIZIONE</small>
        <div class="start-grid" aria-hidden="true">
          <span v-for="n in 5" :key="n" :style="{ '--lamp': n }"></span>
        </div>
        <h1>ACC <em>Pitwall</em></h1>
        <h2>{{ t('把时间留给比赛。', 'More time for racing.') }}</h2>
        <p>
          {{
            t(
              '为《神力科莎：竞速》（ACC）赛事组织者打造的开源服务器管理工具。在 Windows 上编排赛程、管理车队和设置比赛规则。',
              'An open-source Assetto Corsa Competizione server manager for Windows. Plan sessions, build your grid and set race rules in one place.',
            )
          }}
        </p>
        <div class="actions">
          <a :href="repo + '/releases'">
            <svg viewBox="0 0 24 24">
              <path d="M12 2v13m-5-5 5 5 5-5M4 15v5h16v-5" />
            </svg>
            {{ t('下载 Windows 版', 'Get for Windows') }}
          </a>
          <a
            class="try-demo"
            :href="demoPath('event', en)"
            @click="track('demo-open', { placement: 'hero' })"
          >
            <Icon name="flag" />{{ t('抢先体验', 'Try the demo') }} →
          </a>
        </div>
        <a class="license" href="#community"
          ><Icon name="code-xml" />{{ t('免费开源', 'Free and open source') }}
          <b>·</b> MIT License</a
        >
      </div>
      <img class="car" src="/gt3.webp" alt="" fetchpriority="high" />
    </section>
    <section class="benefits wrap">
      <article v-for="[icon, title, body] in benefits" :key="icon">
        <Icon :name="icon" />
        <h3>{{ title }}</h3>
        <p>{{ body }}</p>
      </article>
    </section>
    <section class="showcase" id="features">
      <div class="wrap">
        <div class="heading">
          <h2><i></i>{{ t('功能展示', 'Features') }}</h2>
          <div class="controls">
            <b>0{{ index + 1 }}</b> / 05
            <button @click="step(-1)" :aria-label="t('上一项', 'Previous')">
              ←
            </button>
            <button @click="step(1)" :aria-label="t('下一项', 'Next')">
              →
            </button>
          </div>
        </div>
        <div class="gallery">
          <div class="list">
            <button
              v-for="([id, name, detail], n) in features"
              :key="id"
              :aria-pressed="index === n"
              @click="choose(n, 'tab')"
            >
              <span>0{{ n + 1 }}</span
              >{{ name }}
              <p v-show="index === n">{{ detail }}</p>
            </button>
          </div>
          <div class="display" aria-live="polite">
            <p>{{ active[2] }}</p>
            <button
              class="screen"
              @click="preview"
              @touchstart.passive="begin"
              @touchend="finish"
              @touchcancel="touch = null"
              :aria-label="t('放大截图', 'Enlarge screenshot')"
            >
              <img
                :key="screenshot"
                :src="screenshot"
                :alt="
                  t('ACC Pitwall 桌面端 · ', 'ACC Pitwall desktop · ') +
                  active[1]
                "
                width="1340"
                height="850"
              />
              <svg viewBox="0 0 24 24">
                <path d="M3 9V3h6m6 0h6v6m0 6v6h-6M9 21H3v-6" />
              </svg>
            </button>
            <div class="sectors" aria-hidden="true">
              <span
                v-for="n in features.length"
                :key="n"
                :class="{ lit: n <= index + 1 }"
              ></span>
            </div>
            <a
              class="feature-demo"
              :href="demoPath(featurePages[index], en)"
              @click="
                track('demo-open', {
                  placement: 'features',
                  feature: featureNames[index],
                })
              "
            >
              {{ t('动手体验 · ', 'Try it · ') + active[1] }} →
            </a>
            <aside>
              {{
                t(
                  `ACC Pitwall v${appVersion} · 桌面端截图 · 示例数据`,
                  `ACC Pitwall v${appVersion} · Desktop screenshot · Sample data`,
                )
              }}
            </aside>
          </div>
        </div>
      </div>
    </section>
    <RaceWeekend :en="en" />
    <section id="community" class="wrap">
      <div>
        <small><i></i>OPEN SOURCE</small>
        <h2>
          {{ t('为一起办赛的人开源。', 'Open source for race organizers.') }}
        </h2>
        <p>
          {{
            t(
              'ACC Pitwall 采用 MIT 许可证。你可以免费下载使用，也可以按自己联赛的需求修改代码。办赛时遇到问题，欢迎把复现步骤和建议发到 GitHub。',
              'ACC Pitwall is free to use under the MIT license. Adapt the code to your league, report a problem with steps to reproduce it, or share an idea on GitHub.',
            )
          }}
        </p>
        <div class="actions">
          <a :href="repo"
            ><Icon name="github" />{{ t('查看源码', 'View source') }}</a
          >
          <a :href="repo + '/issues'"
            >{{ t('反馈问题', 'Report an issue') }}<Icon name="arrow-up-right"
          /></a>
        </div>
      </div>
      <div class="resources">
        <a
          v-for="[icon, label, path] in [
            [
              'download',
              t('下载 Windows 版', 'Download for Windows'),
              '/releases',
            ],
            ['book-open', t('阅读使用指南', 'Read the guide'), '#readme'],
            ['scale', 'MIT License', '/blob/main/LICENSE'],
          ]"
          :key="icon"
          :href="repo + path"
        >
          <Icon :name="icon" />{{ label }}<Icon name="arrow-up-right" />
        </a>
      </div>
    </section>
    <section class="faq wrap" aria-labelledby="faq">
      <h2 id="faq"><i></i>{{ t('常见问题', 'Frequently asked questions') }}</h2>
      <details>
        <summary>
          {{
            t(
              'ACC Pitwall 包含游戏服务器吗？',
              'Does ACC Pitwall include the game server?',
            )
          }}
        </summary>
        <p>
          {{
            t(
              'ACC Pitwall 是 Windows 上的服务器配置工具。开赛还需要准备 Assetto Corsa Competizione Dedicated Server。可以先在本机编辑赛事预设和参赛名单，再把配置应用到专用服务器。',
              'ACC Pitwall is a Windows configuration tool. To host a race you also need the Assetto Corsa Competizione Dedicated Server. Prepare your event presets and entry list locally, then apply the configuration to your server.',
            )
          }}
        </p>
      </details>
      <details>
        <summary>
          {{
            t(
              '耐力赛多人共用一辆车，怎样导入参赛名单？',
              'How do I import a shared car for an endurance race?',
            )
          }}
        </summary>
        <p>
          {{
            t(
              '在 CSV 报名表里给同一辆车的车手填写相同的队伍名称。导入车手列表后，逐队核对车号、车型和车手，再检查 entrylist.json。',
              'Use the same team name for drivers sharing a car in your CSV file. After import, check the car number, model and driver lineup for each team, then review entrylist.json.',
            )
          }}
        </p>
      </details>
      <details>
        <summary>
          {{
            t(
              '下一站联赛需要重新配置吗？',
              'Can I reuse my settings for the next round?',
            )
          }}
        </summary>
        <p>
          {{
            t(
              '将本场设置保存为预设。下一站载入预设后，更换赛道，核对天气、赛程和新赛道的 BoP，再另存为新的赛事预设。',
              'Save the current event as a preset. Load it for the next round, change the circuit, check weather, session times and track-specific BoP, then save a new preset.',
            )
          }}
        </p>
      </details>
    </section>
    <aside class="companion wrap" aria-labelledby="fuel-title">
      <div>
        <strong>{{ t('赛前策略', 'Race strategy') }}</strong>
        <h2 id="fuel-title">{{ t('模拟赛车燃油计算器', 'Sim Racing Fuel Calculator') }}</h2>
        <p>{{ t('赛程定好了？输入比赛时长、平均圈速和每圈油耗，算出起跑油量、进站圈数和每站补油量。', 'Race scheduled? Enter the duration, average lap time and fuel per lap to plan your starting fuel, pit laps and refills.') }}</p>
      </div>
      <a href="https://fuel.hwangzhun.com/" target="_blank" rel="noopener">
        {{ t('打开计算器', 'Open calculator') }} <Icon name="arrow-up-right" />
      </a>
    </aside>
  </main>
  <footer class="wrap">
    <span>ACC Pitwall · Hwangzhun</span>
    <a href="/lucide-license.txt">Lucide Icons ↗</a>
    <a href="#top">{{ t('返回顶部', 'Back to top') }} ↑</a>
  </footer>
  <dialog ref="dialog" @click.self="dialog.close()" :aria-label="active[1]">
    <button @click="dialog.close()" :aria-label="t('关闭', 'Close')">×</button>
    <img
      :src="screenshot"
      :alt="t('ACC Pitwall 桌面端 · ', 'ACC Pitwall desktop · ') + active[1]"
    />
  </dialog>
</template>
