import { test } from 'node:test'
import assert from 'node:assert/strict'
import { build } from 'vite'
import { tmpdir } from 'node:os'
import { mkdtemp, readFile, rm } from 'node:fs/promises'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { sections, demoPath } from '../demo/pages.mjs'
import { siteOrigin } from '../seo.mjs'

const root = fileURLToPath(new URL('../', import.meta.url))
const { version } = JSON.parse(
  await readFile(join(root, '../package.json'), 'utf8'),
)
test('domain validation', () => {
  assert.equal(siteOrigin(' https://pitwall.test/ '), 'https://pitwall.test')
  for (const bad of [
    'ftp://example.org',
    'http://example.org',
    'https://example.org/en/',
    'https://example.org/?a=1',
    'https://user@example.org',
    'example.org',
  ])
    assert.throws(() => siteOrigin(bad))
})
for (const origin of ['', 'https://pitwall.test']) {
  test(origin || 'preview with no deployment URL', async (t) => {
    const dir = await mkdtemp(join(tmpdir(), 'pitwall-seo-'))
    const previous = process.env.SITE_URL
    process.env.SITE_URL = origin
    t.after(async () => {
      if (previous === undefined) delete process.env.SITE_URL
      else process.env.SITE_URL = previous
      await rm(dir, { recursive: true })
    })
    await build({ root, logLevel: 'error', build: { outDir: dir } })
    const read = (name) => readFile(join(dir, name), 'utf8')
    for (const [route, lang, phrase] of [
      ['/', 'zh-CN', '参赛名单'],
      ['/en/', 'en', 'entry list'],
    ]) {
      const html = await read(route + 'index.html')
      assert.ok(html.includes('<html lang="' + lang + '"'))
      assert.ok(html.split('<body')[1].includes(phrase))
      assert.ok(html.includes('ACC Pitwall v' + version))
      assert.ok(html.includes('2.webp?v=' + version))
      assert.equal(html.match(/<h1>/g).length, 1)
      assert.equal(html.match(/<details>/g).length, 3)
      assert.equal(html.match(/rel="alternate"/g).length, 3)
      assert.ok(html.includes('hreflang="en" href="' + origin + '/en/"'))
      assert.ok(html.includes('hreflang="zh-CN" href="' + origin + '/"'))
      const data = JSON.parse(
        html.match(/<script type="application\/ld\+json">(.+?)<\/script>/)[1],
      )
      assert.equal(data.inLanguage, lang)
      assert.equal(data.url, origin ? origin + route : undefined)
      if (origin) {
        assert.ok(
          html.includes('rel="canonical" href="' + origin + route + '"'),
        )
        assert.ok(
          html.includes('property="og:url" content="' + origin + route + '"'),
        )
        assert.ok(
          html.includes(
            'name="twitter:image" content="' + origin + '/gt3.webp"',
          ),
        )
      } else assert.doesNotMatch(html, /rel="canonical"|pitwall\.test/)
    }
    const paths = ['/', '/en/']
    for (const section of sections) {
      for (const en of [false, true]) {
        const path = demoPath(section.id, en)
        paths.push(path)
        const html = await read(path + 'index.html')
        assert.ok(html.includes('<html lang="' + (en ? 'en' : 'zh-CN') + '"'))
        assert.ok(html.includes(section[en ? 'en' : 'zh'].tip))
        assert.ok(
          html.includes(
            'hreflang="en" href="' + origin + '/en' + section.path + '"',
          ),
        )
        assert.ok(
          html.includes(
            'hreflang="zh-CN" href="' + origin + section.path + '"',
          ),
        )
        assert.equal(
          html.includes('rel="canonical" href="' + origin + path + '"'),
          !!origin,
        )
        assert.doesNotMatch(html, /analytics-config|recorder.js/)
      }
    }
    if (origin) {
      assert.ok(
        (await read('robots.txt')).includes(
          'Sitemap: ' + origin + '/sitemap.xml',
        ),
      )
      const xml = await read('sitemap.xml')
      assert.deepEqual(
        [...xml.matchAll(/<loc>(.*?)<\/loc>/g)].map((x) => x[1]),
        paths.map((path) => origin + path),
      )
    } else await assert.rejects(read('sitemap.xml'), { code: 'ENOENT' })
  })
}
