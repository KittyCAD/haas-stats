import type { Meta, StoryObj } from '@storybook/react-vite'

import { Button } from './Button'
import { DataTable } from './DataTable'
import { MachinesTable } from './MachinesTable'
import { MachineStatusBadge } from './MachineStatusBadge'
import { MachineStatusSummary } from './MachineStatusSummary'
import { sampleMachines, sampleStatus } from './storyData'

const meta = {
  component: MachinesTable,
  subcomponents: { Button, DataTable, MachineStatusBadge, MachineStatusSummary },
} satisfies Meta<typeof MachinesTable>

export default meta
type Story = StoryObj<typeof meta>

export const Populated = {
  args: {
    machines: sampleMachines,
    machineStatuses: {
      [`${sampleMachines[0].ip}:${sampleMachines[0].port}`]: {
        error: null,
        state: 'ready',
        status: sampleStatus,
      },
    },
    onOpenMachine: () => undefined,
  },
} satisfies Story

export const Empty = {
  args: {
    machines: [],
    machineStatuses: {},
    onOpenMachine: () => undefined,
  },
} satisfies Story
