import { createPinia } from 'pinia'
import { createApp, defineAsyncComponent } from 'vue'
import PopupWindow from './PopupWindow.vue'
import './style.css'

const settings = new URLSearchParams(location.search).has('settings')
createApp(settings ? defineAsyncComponent(() => import('./SettingsWindow.vue')) : PopupWindow)
  .use(createPinia())
  .mount('#app')
