<template>
  <div class="configuration-form config-stack">
    <ConfigSection icon="network" :title="t('workspace.ports')">
      <div class="config-fields three">
        <div class="config-field">
          <label for="udpPort">{{ t('form.udpPort') }}</label>
          <Win11Input v-model.number="configuration.udpPort" id="udpPort" type="number" :min="1" :max="65535" :hint="t('networkPage.udpHint')" />
        </div>
        <div class="config-field">
          <label for="tcpPort">{{ t('form.tcpPort') }}</label>
          <Win11Input v-model.number="configuration.tcpPort" id="tcpPort" type="number" :min="1" :max="65535" :hint="t('networkPage.tcpHint')" />
        </div>
        <div class="config-field">
          <label for="maxConnections">{{ t('form.maxConnections') }}</label>
          <Win11Input v-model.number="configuration.maxConnections" id="maxConnections" type="number" :min="1" :hint="t('networkPage.connectionsHint')" />
        </div>
      </div>
      <p class="config-caption mt-3">{{ tr('计划车辆及换人所需连接','Connections for cars and swaps') }} · {{ connections(configs) || '—' }} + {{tr('观众人数','spectators')}} · {{ t('networkPage.portConflict') }}</p>
    </ConfigSection>

    <ConfigSection icon="visibility" :title="t('networkPage.visibility')">
      <template #aside><span class="config-status">{{ lobbyStatus }}</span></template>
      <ConfigToggle
        v-model="configuration.lanDiscovery"
        :label="t('form.lanDiscovery')"
        :description="t('networkPage.lanDescription')"
      />
      <ConfigToggle
        v-model="configuration.registerToLobby"
        :label="t('form.registerToLobby')"
        :description="t('networkPage.lobbyDescription')"
      />
      <details class="mt-4">
        <summary class="cursor-pointer">{{tr('高级网络设置','Advanced networking')}}</summary>
        <div class="config-field mt-3">
          <label for="publicIP">{{tr('指定公网 IP（可选）','Public IP override (optional)')}}</label>
          <Win11Input id="publicIP" :model-value="configuration.publicIP" @update:model-value="setIP"
            :hint="tr('仅在特定网关下使用。ACC 要求额外握手，失败会导致服务器退出。','Only for special gateways. ACC requires an extra handshake and shuts down if it fails.')" />
        </div>
      </details>
    </ConfigSection>
  </div>
</template>

<script setup lang="ts">
import ConfigSection from './ConfigSection.vue'
import ConfigToggle from './ConfigToggle.vue'
import { computed } from 'vue'
import { isPublic, connections } from '../utils/configCheck'
import { tr } from '../i18n'
import type { Configuration, AllConfigs } from '../types/configuration'
import { t } from '../i18n'
import { Win11Input } from './win11'

const props = defineProps<{
  configs: AllConfigs
  configuration: Configuration
}>()

function setIP(input:string) {
  if(input.trim()) props.configuration.publicIP=input.trim()
  else delete props.configuration.publicIP
}
const lobbyStatus = computed(() => isPublic(props.configs) ? t('networkPage.publicLobby') :
  props.configuration.registerToLobby ? tr('私服 · 大厅可见','Private · listed') : t('networkPage.privateServer'))
</script>

<style scoped>
.network-warning {
  margin-top: 14px;
  padding: 10px 12px;
  border-radius: 6px;
  background: rgb(var(--win11-error-text-rgb) / .09);
  color: rgb(var(--win11-error-text-rgb));
}
</style>
