<script setup>
import { computed, inject } from 'vue'
import { t, tr } from '../../src/i18n'
const props = defineProps({ title: String })
const tips = inject('tips')
const note = computed(() => {
  const is = (...keys) => keys.some((key) => t(key) === props.title)
  if (is('bop.importFromLfm'))
    return tr(
      '这里使用内置样例，未请求 LFM 实时数据。选择赛道和组别，先核对与现有条目的重叠数量。',
      'This uses sample values, not a live LFM feed. Choose a circuit and class to preview overlaps before import.',
    )
  if (
    [
      tr('部署配置', 'Deploy settings'),
      tr('暂存配置', 'Stage settings'),
    ].includes(props.title)
  )
    return tr(
      '核对赛道和进站规则。确认后只更新本页的模拟服务器。',
      'Check the circuit and pit rules. Confirmation only updates the simulated server in this tab.',
    )
  if (
    is('preset.title', 'preset.saveAsDialogTitle', 'preset.updateDialogTitle')
  )
    return tr(
      '预设保存整套配置。体验版只在当前页面保留预设，刷新后恢复三套示例。',
      'A preset captures all seven files. Reloading clears custom presets and restores the three examples.',
    )
  if (!tips.value) return ''
  if (is('common.importExport'))
    return tr(
      '请使用示例名单。CSV 或 JSON 文件只在本地解析，可以先预览分组再导入。',
      'Use sample entries. CSV and JSON files are parsed locally so you can check the grouping before import.',
    )
  if (
    is(
      'title.addEntry',
      'title.editEntry',
      'common.addDriver',
      'common.editDriver',
    )
  )
    return tr(
      '一辆车可以有多名车手。用不同的模拟 Steam ID 测试，例如 S00000000000000099。',
      'Several drivers can share one car. Use unique dummy Steam IDs such as S00000000000000099.',
    )
  if (is('title.addBop', 'title.editBop'))
    return tr(
      '调整只对选中的赛道和车型生效。车队自身的配重也会计入合计。',
      'This change applies to the selected car and track. Team ballast also counts towards the total.',
    )
  if (props.title === tr('配置检查', 'Configuration checks'))
    return tr(
      '点击问题可以回到对应配置。错误会阻止部署，警告提醒你核对规则。',
      'Click an issue to jump to its settings. Errors block deployment. Warnings flag rules worth reviewing.',
    )
})
</script>
<template>
  <p v-if="note" class="demo-note"><strong>DEMO</strong>{{ note }}</p>
</template>
