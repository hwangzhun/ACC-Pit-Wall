import { ref } from 'vue'
import { tr } from '../../i18n'

type NotificationType = 'success' | 'error' | 'warning' | 'info'

interface NotifyOptions {
  type?: NotificationType
  message: string
  duration?: number
}

interface ConfirmOptions {
  title: string
  message: string
  confirmText?: string
  cancelText?: string
  type?: 'warning' | 'info' | 'error'
}

interface NotifyInstance {
  id: number
  type: NotificationType
  message: string
}

let notifyId = 0
const notifications = ref<NotifyInstance[]>([])

const timers = new Map<number, ReturnType<typeof setTimeout>>()

function addNotification(options: NotifyOptions): number {
  const type = options.type || 'info'
  const duration = options.duration ?? 3000
  const existing = notifications.value.find((n) => n.type === type && n.message === options.message)
  const id = existing?.id ?? ++notifyId
  if (!existing) notifications.value.push({ id, type, message: options.message })
  clearTimeout(timers.get(id))
  timers.delete(id)
  if (duration > 0)
    timers.set(
      id,
      setTimeout(() => removeNotification(id), duration),
    )
  return id
}

function removeNotification(id: number) {
  clearTimeout(timers.get(id))
  timers.delete(id)
  notifications.value = notifications.value.filter((n) => n.id !== id)
}

function success(message: string, duration?: number) {
  return addNotification({ type: 'success', message, duration })
}

function error(message: string, duration?: number) {
  return addNotification({ type: 'error', message, duration: duration ?? 5000 })
}

function warning(message: string, duration?: number) {
  return addNotification({ type: 'warning', message, duration })
}

function info(message: string, duration?: number) {
  return addNotification({ type: 'info', message, duration })
}

type Request = ConfirmOptions & { resolve: (value: boolean) => void }
export const confirmation = ref<Request>()
const waiting: Request[] = []

function confirm(options: ConfirmOptions): Promise<boolean> {
  return new Promise((resolve) => {
    const request = { ...options, resolve }
    if (confirmation.value) waiting.push(request)
    else confirmation.value = request
  })
}

export function answer(value: boolean) {
  const request = confirmation.value
  if (!request) return
  confirmation.value = waiting.shift()
  request.resolve(value)
}

export function ask(message: string, options: Partial<Omit<ConfirmOptions, 'message'>> = {}) {
  return confirm({ title: tr('确认操作', 'Confirm action'), ...options, message })
}

const notify = {
  success,
  error,
  warning,
  info,
  confirm,
  remove: removeNotification,
  notifications,
}

export default notify
