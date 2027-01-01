import { sections, sectionAt, demoPath } from './demo/pages.mjs'
import { createServer } from 'vite'
import vue from '@vitejs/plugin-vue'
import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { resolve } from 'node:path'

export function siteOrigin(input) {
  const value = input?.trim()
  if (!value) return ''
  const url = new URL(value)
  if (
    url.protocol !== 'https:' ||
    url.username ||
    url.password ||
    url.pathname !== '/' ||
    url.search ||
    url.hash
  ) {
    throw new Error(
      'SITE_URL must be an HTTPS origin without credentials, path, query or fragment.',
    )
  }
  return url.origin
}

const pages = [
  {
    path: '/',
    lang: 'zh-CN',
    locale: 'zh_CN',
    title: 'ACC Pitwall – 神力科莎：竞速 ACC 服务器配置与管理工具',
    description:
      'ACC Pitwall 是免费的 Windows 开源工具，用于管理《神力科莎：竞速》专用服务器。编排练习、排位和正赛，导入 CSV 参赛名单，调整 BoP，预览 JSON 并复用联赛预设。',
    alt: 'ACC Pitwall · 红白 GT3 赛车驶过赛道',
  },
  {
    path: '/en/',
    lang: 'en',
    locale: 'en_US',
    title: 'ACC Pitwall – Assetto Corsa Competizione Server Manager',
    description:
      'Manage your ACC dedicated server with a free, open-source Windows app. Plan race sessions, import CSV entry lists, adjust BoP and reuse league presets.',
    alt: 'ACC Pitwall · Red and white GT3 car on track',
  },
]
const demos = sections.flatMap((section) =>
  pages.map((page) => {
    const en = page.lang === 'en'
    const copy = section[en ? 'en' : 'zh']
    return {
      ...page,
      section,
      path: demoPath(section.id, en),
      title:
        copy.title + (en ? ' – ACC Pitwall Demo' : ' – ACC Pitwall 抢先体验'),
      description: copy.tip,
    }
  }),
)
function renderDemo(html, page, origin) {
  const en = page.lang === 'en'
  const links = sections
    .map(
      (s) => `<a href="${demoPath(s.id, en)}">${s[en ? 'en' : 'zh'].title}</a>`,
    )
    .join(' · ')
  const intro = `<main class="demo-intro"><h1>${page.title}</h1><p>${page.description}</p>
    <noscript>${en ? 'Enable JavaScript to try the editor.' : '请开启 JavaScript 体验编辑器。'}</noscript>
    <nav>${links}</nav><a href="${en ? '/en/' : '/'}">ACC Pitwall</a></main>`
  return renderHead(html, page, origin).replace('<!--intro-->', intro)
}
function renderHead(html, page, origin) {
  const { lang, title, description, locale, alt } = page
  const versions = page.section
    ? demos.filter((d) => d.section === page.section)
    : pages
  const other = versions.find((item) => item !== page)
  const url = origin + page.path
  const image = origin + '/gt3.webp'
  const data = {
    '@context': 'https://schema.org',
    '@type': page.section ? 'WebApplication' : 'SoftwareApplication',
    name: 'ACC Pitwall',
    description,
    inLanguage: lang,
    operatingSystem: page.section ? 'Any' : 'Windows',
    applicationCategory: 'UtilitiesApplication',
    isAccessibleForFree: true,
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    license: 'https://github.com/hwangzhun/ACC-Pit-Wall/blob/main/LICENSE',
    ...(!page.section && {
      downloadUrl: 'https://github.com/hwangzhun/ACC-Pit-Wall/releases',
    }),
    ...(origin && { url, image }),
  }
  const meta = {
    description,
    robots: 'index, follow, max-image-preview:large',
    'og:type': 'website',
    'og:site_name': 'ACC Pitwall',
    'og:title': title,
    'og:description': description,
    'og:locale': locale,
    'og:locale:alternate': other.locale,
    'twitter:card': 'summary_large_image',
    'twitter:title': title,
    'twitter:description': description,
    ...(origin && {
      'og:url': url,
      'og:image': image,
      'og:image:alt': alt,
      'twitter:image': image,
      'twitter:image:alt': alt,
    }),
  }
  const tags = [
    '<title>' + title + '</title>',
    ...Object.entries(meta).map(
      ([key, value]) =>
        `<meta ${key.startsWith('og:') ? 'property' : 'name'}="${key}" content="${value}">`,
    ),
    ...(origin ? [`<link rel="canonical" href="${url}">`] : []),
    ...[...versions, { lang: 'x-default', path: versions[0].path }].map(
      (p) =>
        `<link rel="alternate" hreflang="${p.lang}" href="${origin + p.path}">`,
    ),
    '<script type="application/ld+json">' + JSON.stringify(data) + '</script>',
  ]
  return html
    .replace('lang="zh-CN"', 'lang="' + lang + '"')
    .replace('<!--seo-->', tags.join('\n    '))
}

export function localizedPages() {
  let config, origin
  return {
    name: 'pitwall-localized-pages',
    configResolved(resolved) {
      config = resolved
      origin = siteOrigin(config.env.SITE_URL)
    },
    transformIndexHtml(html, ctx) {
      if (config.command === 'serve') {
        const route = ctx.originalUrl?.split('?')[0] || '/'
        const section = sectionAt(route)
        if (section) {
          const page = demos.find(
            (p) => p.path === demoPath(section.id, route.startsWith('/en/')),
          )
          return renderDemo(html, page, origin)
        }
        return renderHead(
          html,
          pages[ctx.originalUrl?.startsWith('/en/') ? 1 : 0],
          origin,
        )
      }
    },
    async writeBundle(options) {
      const dist = resolve(config.root, options.dir)
      const html = await readFile(resolve(dist, 'index.html'), 'utf8')
      const server = await createServer({
        root: config.root,
        configFile: false,
        define: { __APP_VERSION__: config.define.__APP_VERSION__ },
        plugins: [vue({ template: { transformAssetUrls: false } })],
        css: { postcss: { plugins: [] } },
        server: { middlewareMode: true, hmr: false, watch: null },
        appType: 'custom',
        optimizeDeps: { noDiscovery: true },
      })
      try {
        const { default: App } = await server.ssrLoadModule('/App.vue')
        for (const page of pages) {
          const body = await renderToString(
            createSSRApp(App, { en: page.lang === 'en' }),
          )
          const file = renderHead(html, page, origin).replace(
            '<div id="app"></div>',
            () => '<div id="app">' + body + '</div>',
          )
          const dir = resolve(dist, '.' + page.path)
          await mkdir(dir, { recursive: true })
          await writeFile(resolve(dir, 'index.html'), file)
        }
      } finally {
        await server.close()
      }
      const demoTemplate = await readFile(
        resolve(dist, 'demo/index.html'),
        'utf8',
      )
      for (const page of demos) {
        const dir = resolve(dist, '.' + page.path)
        await mkdir(dir, { recursive: true })
        await writeFile(
          resolve(dir, 'index.html'),
          renderDemo(demoTemplate, page, origin),
        )
      }
      let robots = 'User-agent: *\nAllow: /\n'
      if (origin) {
        robots += '\nSitemap: ' + origin + '/sitemap.xml\n'
        await writeFile(
          resolve(dist, 'sitemap.xml'),
          [
            '<?xml version="1.0" encoding="UTF-8"?>',
            '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">',
            ...[...pages, ...demos].map(
              (p) => '<url><loc>' + origin + p.path + '</loc></url>',
            ),
            '</urlset>',
            '',
          ].join('\n'),
        )
      } else {
        config.logger.warn(
          'SITE_URL is empty. Skipping canonical, absolute sharing URLs and sitemap.xml.',
        )
      }
      await writeFile(resolve(dist, 'robots.txt'), robots)
    },
  }
}
