<template>
  <div class="about-page">
    <div class="about-brand">
      <img :src="logoHorizontalUrl" :alt="t('title.main')" />
      <p>{{ t('about.tagline') }}</p>
      <dl>
        <div>
          <dt>{{ t('about.versionLabel') }}</dt>
          <dd class="font-mono">v{{ appVersion }}</dd>
        </div>
        <div v-if="authorDisplay">
          <dt>{{ t('about.authorLabel') }}</dt>
          <dd>{{ authorDisplay }}</dd>
        </div>
      </dl>
      <a v-if="repoUrl" :href="repoUrl" target="_blank" rel="noopener noreferrer">
        {{ t('about.viewOnGithub') }}
        <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14" />
        </svg>
      </a>
    </div>
    <div class="about-features">
      <article v-for="item in features" :key="item.key">
        <TechIcons :name="item.icon" />
        <div>
          <h3>{{ t('aboutPage.' + item.key) }}</h3>
          <p>{{ t('aboutPage.' + item.key + 'Description') }}</p>
        </div>
      </article>
      <p class="config-caption">{{ t('about.body2') }}</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { t, currentTheme } from '../i18n'
import TechIcons from '../components/TechIcons.vue'
import logoHorizontalWhiteUrl from '../assets/logo-horizontal-white.svg?url'
import logoHorizontalBlackUrl from '../assets/logo-horizontal-black.svg?url'

const appVersion = __APP_VERSION__
const authorDisplay = __APP_AUTHOR__.trim()
const repoUrl = __APP_REPO_URL__.trim()
const logoHorizontalUrl = computed(() =>
  currentTheme.value === 'light' ? logoHorizontalBlackUrl : logoHorizontalWhiteUrl
)

const features = [
  { key: 'configure', icon: 'SettingsIcon' },
  { key: 'validate', icon: 'CodeIcon' },
  { key: 'deploy', icon: 'RocketIcon' }
]
</script>

<style scoped>
.about-page {
  display: grid;
  grid-template-columns: 2fr 3fr;
  border-radius: 10px;
  background: var(--win11-surface);
  border: var(--win11-card-border);
  box-shadow: var(--win11-card-shadow);
}
.about-brand, .about-features { padding: clamp(22px, 4cqi, 52px); }
.about-brand { border-right: 1px solid var(--win11-border); }
img { height: 64px; margin-bottom: 20px; }
dl { margin: 28px 0; }
dl div { display: flex; gap: 12px; justify-content: space-between; margin: 12px 0; }
dt, p { color: var(--win11-text-secondary); line-height: 1.7; }
a, article { display: flex; align-items: center; gap: 8px; }
a { width: fit-content; color: var(--config-accent); font-weight: var(--weight-emphasis); }
a:hover { text-decoration: underline; }
article {
  align-items: start;
  gap: 14px;
  padding-bottom: 18px;
  margin-bottom: 18px;
  border-bottom: 1px solid var(--win11-border);
}
article > svg { margin-top: 2px; flex-shrink: 0; color: var(--config-accent); }
h3 { font-size: var(--type-section); font-weight: var(--weight-emphasis); margin-bottom: 4px; }
@container (max-width: 680px) {
  .about-page { grid-template-columns: 1fr; }
  .about-brand { border-right: 0; border-bottom: 1px solid var(--win11-border); }
}
</style>
