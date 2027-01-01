<template>
  <div class="assist-rules-form config-stack">
    <ConfigSection icon="gauge" :title="t('assistPage.stabilityTitle')">
      <template #aside>
        <div class="config-actions">
          <Win11Button
            v-for="level in [0, 50, 100]"
            :key="level"
            size="small"
            :aria-pressed="assistRules.stabilityControlLevelMax === level"
            :variant="assistRules.stabilityControlLevelMax === level ? 'primary' : 'secondary'"
            @click="assistRules.stabilityControlLevelMax = level"
          >
            {{ level === 0 ? t('assistPage.stabilityOff') : level === 100 ? t('assistPage.stabilityUnlimited') : '50%' }}
          </Win11Button>
        </div>
      </template>
      <Win11Slider
        v-model="assistRules.stabilityControlLevelMax"
        :label="t('form.stabilityControlLevelMax')"
        unit="%"
      />
      <p class="config-caption" v-if="assistRules.stabilityControlLevelMax===0">{{tr('设为 0 也会关闭键盘、鼠标和手柄车手的稳定辅助。','Zero also disables stability control for keyboard, mouse and gamepad users.')}}</p>
      <p class="config-caption">{{ t('assistPage.stabilityDescription') }}</p>
    </ConfigSection>

    <div class="config-pair">
      <ConfigSection v-for="group in assistGroups" :key="group.icon" :icon="group.icon" :title="group.title">
        <template #aside>
          <span class="config-status">
            {{ t('assistPage.allowed') }} {{ group.items.filter(item => isAllowed(item.key)).length }} / {{ group.items.length }}
          </span>
        </template>
        <ConfigToggle
          v-for="item in group.items"
          :key="item.key"
          :label="item.label"
          :description="item.description"
          :model-value="isAllowed(item.key)"
          @update:model-value="assistRules[item.key] = $event ? 0 : 1"
        />
      </ConfigSection>
    </div>
    <p class="config-caption">{{ t('assistPage.ruleMeaning') }}</p>
  </div>
</template>

<script setup lang="ts">
import ConfigSection from './ConfigSection.vue'
import ConfigToggle from './ConfigToggle.vue'
import { computed } from 'vue'
import type { AssistRules } from '../types/configuration'
import { t,tr } from '../i18n'
import { Win11Slider, Win11Button } from './win11'

type AssistKey = Exclude<keyof AssistRules, 'stabilityControlLevelMax'>
interface AssistItem { key: AssistKey; label: string; description: string }
const props = defineProps<{ assistRules: AssistRules }>()

const drivingItems = computed<AssistItem[]>(() => [
  { key: 'disableIdealLine', label: t('assistPage.allowIdealLine'), description: t('assistPage.idealLineDescription') },
  { key: 'disableAutosteer', label: t('assistPage.allowAutosteer'), description: t('assistPage.autosteerDescription') },
  { key: 'disableAutoGear', label: t('assistPage.allowAutoGear'), description: t('assistPage.autoGearDescription') },
  { key: 'disableAutoClutch', label: t('assistPage.allowAutoClutch'), description: t('assistPage.autoClutchDescription') }
])
const automationItems = computed<AssistItem[]>(() => [
  { key: 'disableAutoPitLimiter', label: t('assistPage.allowAutoPitLimiter'), description: t('assistPage.autoPitLimiterDescription') },
  { key: 'disableAutoEngineStart', label: t('assistPage.allowAutoEngineStart'), description: t('assistPage.autoEngineStartDescription') },
  { key: 'disableAutoWiper', label: t('assistPage.allowAutoWiper'), description: t('assistPage.autoWiperDescription') },
  { key: 'disableAutoLights', label: t('assistPage.allowAutoLights'), description: t('assistPage.autoLightsDescription') }
])

const assistGroups = computed(() => [
  { title: t('assistPage.drivingGroup'), icon: 'wheel', items: drivingItems.value },
  { title: t('assistPage.automationGroup'), icon: 'controls', items: automationItems.value }
] as const)

function isAllowed(key: AssistKey): boolean { return Number(props.assistRules[key]) === 0 }
</script>
