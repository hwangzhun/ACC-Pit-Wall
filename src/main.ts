import { createApp } from 'vue'
import 'flag-icons/css/flag-icons.min.css'
import App from './App.vue'
import './style.css'

if ('__PITWALL_SOFT_FRAME__' in window) {
  document.documentElement.classList.add('soft-frame')
}

const app = createApp(App)
app.mount('#app')
