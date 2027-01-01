import { createSSRApp, createApp } from 'vue'
import App from './App.vue'
import { setupAnalytics } from './analytics'
import './style.css'
import './motion.css'

const url = new URL(location.href)
const en = /^\/en(?:\/|$)/.test(url.pathname)
const lang = url.searchParams.get('lang')
if (lang === 'zh' || lang === 'en') {
  url.pathname = lang === 'en' ? '/en/' : '/'
  url.searchParams.delete('lang')
  if (en !== (lang === 'en')) location.replace(url)
  else history.replaceState(null, '', url)
}
if (!['zh', 'en'].includes(lang) || en === (lang === 'en')) {
  const mount = document.querySelector('#app')
  const create = mount.hasChildNodes() ? createSSRApp : createApp
  create(App, { en }).mount(mount)
  setupAnalytics()
}
