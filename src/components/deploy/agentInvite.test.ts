import { describe, expect, it } from 'vitest'
import { parseInvite, shareInvite } from './agentInvite'
import type { Profile } from './agentDisplay'

const profile: Profile = {
  connectionType: 'agent', host: '2001:db8::1', port: 9843,
  certificate: 'ZGVtbw==', name: 'private', id: 'local', fingerprint: 'digest'
}
const code = 'a'.repeat(43) + '='
describe('Agent invitations', () => {
  it('round trips only connection details, certificate and invite code', () => {
    const text = shareInvite(profile, code)
    expect(text).not.toContain('private')
    expect(parseInvite(' ' + text + '\n')).toEqual({
      host: profile.host, port: 9843, bundle: profile.certificate + '.' + code
    })
  })
  it('rejects malformed shares and leaves legacy codes to manual pairing', () => {
    const text = shareInvite(profile, code)
    for (const bad of [text + '|extra', text.slice(0,-1), text.replace('9843','65536'),
      text.replace(profile.host,'bad/host'), profile.certificate + '.' + code]) {
      expect(parseInvite(bad)).toBeUndefined()
    }
  })
})
