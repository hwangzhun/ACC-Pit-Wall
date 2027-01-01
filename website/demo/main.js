import { createApp, ref } from 'vue'
import { currentLanguage, setTheme } from '../../src/i18n'
import 'flag-icons/css/flag-icons.min.css'
import '../../src/style.css'
import Demo from './Demo.vue'
import DialogHelp from './DialogHelp.vue'
import { host } from './bridge'
import './demo.css'

// The demo starts in light mode and respects a visitor's saved dark theme.
if (localStorage.getItem('acc-server-manager.theme') !== 'dark')
  setTheme('light')
currentLanguage.value = location.pathname.startsWith('/en/') ? 'en' : 'zh'
createApp(Demo)
  .provide('exampleServer', { host, credential: 'demo-only' })
  .provide('dialogHelp', DialogHelp)
  .provide('tips', ref(true))
  .mount('#app')
