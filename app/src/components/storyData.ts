import type { AlarmStatus } from '../api/generated/AlarmStatus'
import type { CachedMachine } from '../api/generated/CachedMachine'
import type { MachineStatusResponse } from '../api/generated/MachineStatusResponse'
import type { StatusField } from '../api/generated/StatusField'

export const sampleMachine = {
  devices: [
    {
      model: 'VF-3SSYT',
      name: 'VF-3SSYT',
      serial_number: '1234567',
      software_version: '100.24.000.1000',
      uuid: 'haas-vf3ssyt',
    },
  ],
  endpoint: 'http://192.168.1.55:8082',
  instance_id: 42,
  ip: '192.168.1.55',
  port: 8082,
  sender: 'Haas MTConnect',
  version: '2.0.0',
} satisfies CachedMachine

export const sampleMachines = [
  sampleMachine,
  {
    ...sampleMachine,
    devices: [{ ...sampleMachine.devices[0], model: 'UMC-500', name: 'UMC-500', serial_number: '7654321' }],
    endpoint: 'http://192.168.1.72:8082',
    ip: '192.168.1.72',
  },
] satisfies CachedMachine[]

export const sampleFields = [
  {
    data_item_id: 'rstat',
    label: 'Execution',
    sequence: 41822,
    timestamp: '2026-05-22T16:18:12Z',
    value: 'ACTIVE',
  },
  {
    data_item_id: 'ncprog',
    label: 'Program',
    sequence: 41823,
    timestamp: '2026-05-22T16:18:13Z',
    value: 'OP10_BRACKET.NC',
  },
  {
    data_item_id: 'fdovrd',
    label: 'Feedrate override',
    sequence: 41824,
    timestamp: '2026-05-22T16:18:14Z',
    value: '100 %',
  },
] satisfies StatusField[]

export const sampleAlarms = [
  {
    alarm_number: 120,
    text: 'Low air pressure',
    timestamp: '2026-05-22T16:15:09Z',
  },
] satisfies AlarmStatus[]

export const sampleStatus = {
  device: 'VF-3SSYT',
  endpoint: sampleMachine.endpoint,
  ip: sampleMachine.ip,
  port: sampleMachine.port,
  status: {
    buffer_size: 131072,
    creation_time: '2026-05-22T16:18:15Z',
    devices: [
      {
        alarms: [],
        cycle: [sampleFields[0]],
        name: 'VF-3SSYT',
        overrides: [sampleFields[2]],
        production: [sampleFields[1]],
        spindle: [
          {
            data_item_id: 'sspeed',
            label: 'Spindle speed',
            sequence: 41825,
            timestamp: '2026-05-22T16:18:15Z',
            value: '8100 REVOLUTION/MINUTE',
          },
        ],
        summary: sampleFields.slice(0, 2),
        uuid: 'haas-vf3ssyt',
      },
    ],
    first_sequence: 41000,
    instance_id: 42,
    last_sequence: 41825,
    next_sequence: 41826,
    sender: 'Haas MTConnect',
    version: '2.0.0',
  },
} satisfies MachineStatusResponse
