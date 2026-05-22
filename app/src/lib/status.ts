import type { AlarmStatus } from '../api/generated/AlarmStatus'
import type { CachedMachine } from '../api/generated/CachedMachine'
import type { DeviceStatus } from '../api/generated/DeviceStatus'
import type { MachineStatusResponse } from '../api/generated/MachineStatusResponse'
import type { StatusField } from '../api/generated/StatusField'

export type MachineStatusTone = 'running' | 'idle' | 'alarm' | 'unavailable' | 'unknown'

export function machineTitle(machine: CachedMachine) {
  const device = machine.devices[0]
  return device?.name || machine.ip
}

export function machineSubtitle(machine: CachedMachine) {
  const device = machine.devices[0]
  return [device?.model, device?.serial_number].filter(Boolean).join(' / ') || machine.endpoint
}

export function statusTone(status: MachineStatusResponse | null | undefined): MachineStatusTone {
  if (!status) return 'unknown'
  const alarms = status.status.devices.flatMap((device) => device.alarms)
  if (alarms.length > 0) return 'alarm'

  const execution = findField(status.status.devices, 'execution')
  const value = execution?.value.toLowerCase() ?? ''
  if (['active', 'executing', 'run', 'running'].some((candidate) => value.includes(candidate))) {
    return 'running'
  }
  if (['idle', 'ready', 'stopped', 'feed hold', 'program stopped'].some((candidate) => value.includes(candidate))) {
    return 'idle'
  }
  if (value.includes('unavailable')) return 'unavailable'
  return 'unknown'
}

export function statusLabel(tone: MachineStatusTone) {
  switch (tone) {
    case 'running':
      return 'Running'
    case 'idle':
      return 'Idle'
    case 'alarm':
      return 'Alarm'
    case 'unavailable':
      return 'Unavailable'
    case 'unknown':
      return 'Cached'
  }
}

export function allAlarms(status: MachineStatusResponse | null | undefined): AlarmStatus[] {
  return status?.status.devices.flatMap((device) => device.alarms) ?? []
}

export function allFields(device: DeviceStatus): StatusField[] {
  return [...device.summary, ...device.cycle, ...device.production, ...device.overrides, ...device.spindle]
}

export function findField(devices: DeviceStatus[], labelNeedle: string): StatusField | undefined {
  const needle = labelNeedle.toLowerCase()
  for (const device of devices) {
    const field = allFields(device).find(
      (candidate) =>
        candidate.label.toLowerCase().includes(needle) ||
        candidate.data_item_id.toLowerCase().includes(needle),
    )
    if (field) return field
  }
  return undefined
}

export function formatSequenceRange(status: MachineStatusResponse | null | undefined) {
  if (!status) return 'Unavailable'
  const first = status.status.first_sequence
  const last = status.status.last_sequence
  return `${first.toLocaleString()}-${last.toLocaleString()}`
}

export function formatTimestamp(value: string | null | undefined) {
  if (!value) return 'Unavailable'
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return value
  return date.toLocaleString([], {
    dateStyle: 'medium',
    timeStyle: 'medium',
  })
}
