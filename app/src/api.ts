import type { MachineDevicesResponse } from './api/generated/MachineDevicesResponse'
import type { MachinesResponse } from './api/generated/MachinesResponse'
import type { MachineStatusResponse } from './api/generated/MachineStatusResponse'

export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
  ) {
    super(message)
  }
}

async function fetchJson<T>(path: string): Promise<T> {
  const response = await fetch(path, {
    headers: {
      Accept: 'application/json',
    },
  })
  if (!response.ok) {
    const body = await response.text()
    const detail = body.trim() ? `: ${body}` : ''
    throw new ApiError(`${response.status} ${response.statusText}${detail}`, response.status)
  }
  return (await response.json()) as T
}

export function fetchMachines() {
  return fetchJson<MachinesResponse>('/v1/machines')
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
