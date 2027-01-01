// Keep the public paths independent of desktop component names.
export const sections = [
  [
    'event',
    '',
    '赛事配置',
    'Event setup',
    '先试着换一条赛道，调节降雨，再向下滚动，修改练习、排位和正赛的时长。切换页面会保留你的改动。',
    'Pick a circuit, adjust the rain and scroll down to edit practice, qualifying and race lengths. Your edits follow you between pages.',
  ],
  [
    'eventRules',
    'rules',
    '赛事规则',
    'Race rules',
    '为正赛设置强制进站次数，再决定是否换胎、加油或更换车手。右上角的配置检查会提示规则冲突。',
    'Set a mandatory stop, then choose whether to require tyres, fuel or a driver swap. Use the checks in the header to catch conflicts.',
  ],
  [
    'assistRules',
    'assists',
    '驾驶辅助',
    'Driving assists',
    '试着禁用理想路线或限制稳定控制。使用公开服务器时，留意页面上方的规则提示。',
    'Try disabling the ideal line or limiting stability control. Watch for rule warnings when the server is public.',
  ],
  [
    'entryList',
    'entries',
    '车手与车队',
    'Entry list',
    '展开车手名单，点击姓名编辑资料。也可以切换到表格核对车号、车型和参赛车手。请使用虚构资料。',
    'Expand a crew and click a name to edit a driver. Switch to table view to check numbers, cars and drivers. Use fictional details.',
  ],
  [
    'bop',
    'bop',
    '性能平衡',
    'Balance of Performance',
    '按赛道和车型调整配重与进气限制，再回到车队检查合计值。这里的 BoP 均为演示数据。',
    'Adjust ballast and restrictors for each car and track. Return to the entry list to check totals. All BoP values are examples.',
  ],
  [
    'preview',
    'json',
    'JSON 预览',
    'JSON preview',
    '选择 event.json 查看刚才编辑的赛程。七份配置随表单同步更新，下载会在浏览器中生成实际文件。',
    'Select event.json to inspect your sessions. All seven files reflect your edits. Download creates a real file in your browser.',
  ],
  [
    'deploy',
    'agent',
    '远程部署',
    'Remote deployment',
    '点击「连接」，试着部署配置并启动 ACC Server。这里的主机、运行状态和日志都是模拟的，不会连接真实服务器。',
    'Click Connect, deploy settings and start ACC Server. The host, status and logs are simulated. No real server is contacted.',
  ],
  [
    'settings',
    'server',
    '服务器设置',
    'Server settings',
    '给比赛起个名字，选择车辆组，设置发车位数量。请勿填写真实密码。刷新页面会清空改动和自建预设。',
    'Name your race, choose a car class and set the grid size. Never enter real passwords. Reloading clears edits and custom presets.',
  ],
  [
    'configuration',
    'network',
    '网络配置',
    'Network settings',
    '把连接数改到低于计划车位，看看配置检查如何提示你。多人轮换和观众也需要连接名额。',
    'Reduce connections below your grid size to trigger a check. Remember to leave space for driver swaps and spectators.',
  ],
  [
    'about',
    'about',
    '关于 ACC Pitwall',
    'About ACC Pitwall',
    '这里可以体验 Pitwall 的前端。要连接自己的专服、保存长期预设，请下载 Windows 客户端。',
    'Download the Windows app to connect your server and keep presets between sessions.',
  ],
].map(([id, slug, zh, en, zhTip, enTip]) => ({
  id,
  path: '/demo/' + (slug ? slug + '/' : ''),
  zh: { title: zh, tip: zhTip },
  en: { title: en, tip: enTip },
}))
export function demoPath(id, en) {
  return (en ? '/en' : '') + sections.find((section) => section.id === id).path
}
export function sectionAt(path) {
  const route = path
    .replace(/^\/en\//, '/')
    .replace(/index\.html$/, '')
    .replace(/\/?$/, '/')
  return sections.find((s) => s.path === route)
}
