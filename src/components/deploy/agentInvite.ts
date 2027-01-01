import type { Profile } from './agentDisplay'

export function shareInvite(profile: Profile, code: string) {
  return ['PW1', profile.host, profile.port, profile.certificate + '.' + code].join('|')
}

export function parseInvite(text: string) {
  const [prefix, host, port, bundle, extra] = text.trim().split('|')
  if (prefix !== 'PW1' || extra !== undefined || !/^[a-zA-Z0-9.:%_-]{1,253}$/.test(host || '') ||
      !/^\d{1,5}$/.test(port || '') || +port < 1 || +port > 65535 ||
      !/^[a-zA-Z0-9+/]+=*\.[a-zA-Z0-9+/]{43}=$/.test(bundle || '')) return
  return { host, port: Number(port), bundle }
}
