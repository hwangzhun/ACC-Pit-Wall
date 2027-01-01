<template>
  <section class="json-preview">
    <div class="file-list" :aria-label="t('previewPage.currentFile')" role="group">
      <button
        v-for="fileName in configFiles"
        :key="fileName"
        :aria-pressed="activeFile === fileName"
        @click="activeFile = fileName"
      >
        <span aria-hidden="true">{ }</span>
        {{ fileName }}
      </button>
    </div>
    <div class="editor">
      <div class="editor-toolbar">
        <div>
          <h3>{{ activeFile }}</h3>
          <div class="config-caption">
            {{ t('previewPage.lines') }} {{ lines.length }} · {{ jsonSize }} · UTF-16LE · <span :class="{ 'win11-error': ruleError }">{{ t('previewPage.validJson') }} · {{ruleError || (checks.warnings.length?tr('警告 ','Warnings ')+checks.warnings.length:tr('检查通过','Checks passed'))}}</span>
          </div>
        </div>
        <div class="config-actions">
          <Win11Button v-if="activeFile==='settings.json'" variant="secondary" @click="masked=!masked">{{masked?tr('显示密码','Show passwords'):tr('隐藏密码','Hide passwords')}}</Win11Button>
          <Win11Button variant="secondary"  :disabled="!!ruleError" @click="copyToClipboard">
            <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 5H6a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2v-1M8 5a2 2 0 002 2h2a2 2 0 002-2M8 5a2 2 0 012-2h2a2 2 0 012 2m0 0h2a2 2 0 012 2v3m2 4H10m0 0l3-3m-3 3l3 3" />
            </svg>
            {{ copiedFile === activeFile ? t('previewPage.copied') : masked && activeFile==='settings.json' ? tr('复制原文','Copy original') : t('previewPage.copy') }}
          </Win11Button>
          <Win11Button :disabled="!!ruleError" @click="downloadSingleFile(activeFile)">
            <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
            </svg>
            {{ t('previewPage.download') }}
          </Win11Button>
        </div>
      </div>
      <pre :key="activeFile" tabindex="0" :aria-label="activeFile"><code><span
        v-for="(line, index) in lines"
        :key="index"
        class="code-line"
        :data-line="index + 1"
      ><span class="json-key">{{ line.key }}</span>{{ line.value }}</span></code></pre>
    </div>
  </section>
</template>

<script setup lang="ts">
import { ref, computed, onUnmounted } from 'vue'
import type { AllConfigs } from '../types/configuration'
import { inspect } from '../utils/configCheck'
import { tr } from '../i18n'
import { downloadSingleConfig } from '../utils/configManager'
import { t } from '../i18n'
import { notify, Win11Button } from '../components/win11'

const props = defineProps<{ configs: AllConfigs }>()
const activeFile = ref('settings.json')
const checks=computed(()=>inspect(props.configs))
const ruleError=computed(()=>checks.value.issues.find(i=>!i.warning && (i.tab===fileNameToKey[activeFile.value] ||
  (['event','eventRules'].includes(i.tab)&&['event.json','eventRules.json'].includes(activeFile.value))))?.message)
const copiedFile = ref('')
let copyTimer: number | undefined

const fileNameToKey: Record<string, keyof AllConfigs> = {
  'configuration.json': 'configuration',
  'settings.json': 'settings',
  'event.json': 'event',
  'eventRules.json': 'eventRules',
  'assistRules.json': 'assistRules',
  'entrylist.json': 'entryList',
  'bop.json': 'bop'
}

const configFiles = Object.keys(fileNameToKey)
const masked=ref(true)
const raw=computed(()=>props.configs[fileNameToKey[activeFile.value]])
const activeJson = computed(() => JSON.stringify(raw.value,(key,value)=>masked.value && /password$/i.test(key) && value ? '••••••' : value,2))
const lines = computed(() => activeJson.value.split('\n').map(line => {
  const key = line.match(/^\s*"(?:[^"\\]|\\.)*":/)?.[0] ?? ''
  return { key, value: line.slice(key.length) }
}))
const jsonSize = computed(() => {
  const bytes = 2+JSON.stringify(raw.value,null,2).length*2
  return bytes < 1024 ? String(bytes) + ' B' : (bytes / 1024).toFixed(1) + ' KB'
})

async function downloadSingleFile(fileName: string) {
  const key = fileNameToKey[fileName]
  try {
    await downloadSingleConfig(fileName, props.configs[key])
  } catch {
    notify.error(t('workspace.downloadFailed'))
  }
}

async function copyToClipboard() {
  const file = activeFile.value
  try {
    await navigator.clipboard.writeText(JSON.stringify(raw.value,null,2))
    copiedFile.value = file
    window.clearTimeout(copyTimer)
    copyTimer = window.setTimeout(() => { copiedFile.value = '' }, 1600)
  } catch {
    notify.error(t('workspace.copyFailed'))
  }
}

onUnmounted(() => window.clearTimeout(copyTimer))
</script>

<style scoped>
.json-preview {
  display: grid;
  grid-template-columns: 210px minmax(0, 1fr);
  border: var(--win11-card-border);
  background: var(--win11-surface);
  border-radius: 10px;
  box-shadow: var(--win11-card-shadow);
  overflow: hidden;
}
.file-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px;
  border-right: 1px solid var(--win11-border);
}
.file-list button {
  flex: none;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  color: var(--win11-text-secondary);
  border-radius: 6px;
}
.file-list button span {
  font: 600 12px monospace;
  letter-spacing: -2px;
}
.file-list button:hover { background: var(--win11-control-bg); color: var(--win11-text); }
.file-list button[aria-pressed="true"] {
  color: var(--config-accent);
  background: color-mix(in srgb, var(--win11-accent) 12%, transparent);
  font-weight: var(--weight-emphasis);
}
.editor { display: flex; flex-direction: column; min-width: 0; }
.editor-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 20px;
  gap: 10px;
  flex-wrap: wrap;
  border-bottom: 1px solid var(--win11-border);
}
h3 { font-weight: var(--weight-emphasis); margin-bottom: 3px; }
pre {
  flex: 1 0 auto;
  height: max(300px, calc(100vh - 315px));
  padding: 16px 0;
  overflow: auto;
  line-height: 1.7;
  font-size: 13px;
  background: color-mix(in srgb, var(--win11-bg) 55%, var(--win11-surface));
}
.code-line { display: block; width: max-content; min-width: 100%; padding-right: 20px; }
.code-line:hover { background: var(--win11-control-bg); }
.code-line::before {
  display: inline-block;
  content: attr(data-line);
  width: 5em;
  padding-right: 16px;
  text-align: right;
  margin-right: 16px;
  color: var(--win11-text-secondary);
  border-right: 1px solid var(--win11-border);
  user-select: none;
}
.json-key { color: var(--config-accent); }
@container (max-width: 720px) {
  .json-preview { grid-template-columns: minmax(0, 1fr); }
  .file-list { flex-flow: row wrap; padding: 8px; border: 0; border-bottom: 1px solid var(--win11-border); }
  .file-list button { font-size: var(--type-caption); padding: 6px 8px; }
  .file-list button span { display: none; }
  pre { height: max(260px, calc(100vh - 440px)); }
}
</style>
