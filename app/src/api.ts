import type { DiscoveryScanResponse } from './api/generated/DiscoveryScanResponse'
import type { MachineDevicesResponse } from './api/generated/MachineDevicesResponse'
import type { MachineEventsResponse } from './api/generated/MachineEventsResponse'
import type { MachinesResponse } from './api/generated/MachinesResponse'
import type { MachineStatusResponse } from './api/generated/MachineStatusResponse'
import type { MachineToolsResponse } from './api/generated/MachineToolsResponse'

export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
  ) {
    super(message)
  }
}

function parseJsonBody(body: string): unknown | null {
  try {
    const parsed: unknown = JSON.parse(body)
    return parsed
  } catch {
    return null
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object'
}

function stringField(value: unknown, field: string): string | null {
  if (!isRecord(value)) return null

  const fieldValue = value[field]
  return typeof fieldValue === 'string' && fieldValue.trim() ? fieldValue : null
}

function responseErrorMessage(response: Response, body: string): string {
  const status = `${response.status} ${response.statusText}`
  const trimmedBody = body.trim()
  if (!trimmedBody) return status

  const parsedBody = parseJsonBody(trimmedBody)
  const message = stringField(parsedBody, 'message')
  if (!message) return `${status}: ${trimmedBody}`

  const metadata = [stringField(parsedBody, 'error_code'), stringField(parsedBody, 'request_id')]
    .filter((value): value is string => Boolean(value))
    .join(', ')

  return metadata ? `${status}: ${message} (${metadata})` : `${status}: ${message}`
}

async function fetchJson<T>(path: string, init?: RequestInit): Promise<T> {
  const headers = new Headers(init?.headers)
  headers.set('Accept', 'application/json')

  const response = await fetch(path, {
    ...init,
    headers,
  })
  if (!response.ok) {
    const body = await response.text()
    throw new ApiError(responseErrorMessage(response, body), response.status)
  }
  return (await response.json()) as T
}

export function fetchMachines() {
  return fetchJson<MachinesResponse>('/v1/machines')
}

export function triggerDiscoveryScan() {
  return fetchJson<DiscoveryScanResponse>('/v1/discovery/scan', { method: 'POST' })
}

export function fetchMachineDevices(ip: string, port?: number) {
  const params = new URLSearchParams()
  if (port) params.set('port', String(port))
  const suffix = params.size ? `?${params}` : ''
  return fetchJson<MachineDevicesResponse>(`/v1/machines/${ip}/devices${suffix}`)
}

export function fetchMachineStatus(ip: string, device?: string, port?: number) {
  const params = new URLSearchParams()
  if (device) params.set('device', device)
  if (port) params.set('port', String(port))
  const suffix = params.size ? `?${params}` : ''
  return fetchJson<MachineStatusResponse>(`/v1/machines/${ip}/status${suffix}`)
}

export function fetchMachineTools(ip: string, device?: string, port?: number) {
  const params = new URLSearchParams()
  if (device) params.set('device', device)
  if (port) params.set('port', String(port))
  const suffix = params.size ? `?${params}` : ''
  return fetchJson<MachineToolsResponse>(`/v1/machines/${ip}/tools${suffix}`)
}

export function fetchMachineEvents(ip: string, device?: string, port?: number) {
  const params = new URLSearchParams()
  if (device) params.set('device', device)
  if (port) params.set('port', String(port))
  const suffix = params.size ? `?${params}` : ''
  return fetchJson<MachineEventsResponse>(`/v1/machines/${ip}/events${suffix}`)
}
