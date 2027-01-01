const overrides = globalThis.PITWALL_ANALYTICS || {}
const config = (key, fallback) =>
  overrides[key]?.trim() || fallback?.trim() || ''
let googleMode
let pending
let umamiReady = false
let started = false

function load(src, websiteId, ready, failed) {
  const tag = document.createElement('script')
  tag.async = true
  if (websiteId) tag.dataset.websiteId = websiteId
  tag.onload = ready
  tag.onerror = failed
  tag.src = src
  document.head.append(tag)
}

function setupGoogle() {
  const ga = config('GA4_MEASUREMENT_ID', import.meta.env.GA4_MEASUREMENT_ID)
  const gtm = config('GTM_CONTAINER_ID', import.meta.env.GTM_CONTAINER_ID)
  const id = /^G-[A-Z0-9]+$/.test(ga) ? ga : null
  const container = /^GTM-[A-Z0-9]+$/.test(gtm) ? gtm : null
  if (!id && !container) return
  window.dataLayer ||= []
  const failed = () => {
    googleMode = null
  }
  if (container) {
    // The container exclusively owns the page view and all Google events.
    if (id) window.dataLayer.push({ ga4_measurement_id: id })
    window.dataLayer.push({ 'gtm.start': Date.now(), event: 'gtm.js' })
    load(
      'https://www.googletagmanager.com/gtm.js?id=' + container,
      null,
      null,
      failed,
    )
    googleMode = 'gtm'
  } else {
    window.gtag ||= function () {
      window.dataLayer.push(arguments)
    }
    window.gtag('js', new Date())
    window.gtag('config', id)
    load(
      'https://www.googletagmanager.com/gtag/js?id=' + id,
      null,
      null,
      failed,
    )
    googleMode = 'ga4'
  }
}

function send(name, props) {
  try {
    Promise.resolve(window.umami?.track?.(name, props)).catch(() => {})
  } catch {
    /* Analytics must never interrupt the UI. */
  }
}

export function setupAnalytics() {
  if (
    started ||
    !import.meta.env.PROD ||
    navigator.doNotTrack === '1' ||
    navigator.globalPrivacyControl
  )
    return
  const site = config('SITE_URL', import.meta.env.SITE_URL)
  if (!site || location.protocol !== 'https:') return
  try {
    if (new URL(site).origin !== location.origin) return
  } catch {
    return
  }
  started = true
  try {
    setupGoogle()
  } catch {
    googleMode = null
  }
  const id = config('UMAMI_WEBSITE_ID', import.meta.env.UMAMI_WEBSITE_ID)
  if (!id) return
  pending = []
  try {
    load(
      'https://umami.hwangzhun.com/script.js',
      id,
      () => {
        umamiReady = true
        const events = pending
        pending = null
        for (const args of events) send(...args)
      },
      () => {
        pending = null
      },
    )
    load('https://umami.hwangzhun.com/recorder.js', id)
  } catch {
    pending = null
  }
}

export function track(name, fields = {}) {
  const props = {
    locale: document.documentElement.lang.startsWith('zh') ? 'zh' : 'en',
    ...fields,
  }
  const event = name.replaceAll('-', '_')
  try {
    if (googleMode === 'gtm')
      window.dataLayer.push({ event, pitwall_params: props, _clear: true })
    if (googleMode === 'ga4') window.gtag('event', event, props)
  } catch {
    googleMode = null
  }
  if (pending?.length < 30) pending.push([name, props])
  else if (umamiReady) send(name, props)
}
