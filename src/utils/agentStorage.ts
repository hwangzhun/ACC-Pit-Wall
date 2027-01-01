// Resolve lazily so importing the session helpers does not require a browser.
export function agentStorage() {
  return localStorage
}
