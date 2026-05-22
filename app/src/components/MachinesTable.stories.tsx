import type { Meta, StoryObj } from '@storybook/react-vite'

import { Button } from './Button'
import { DataTable } from './DataTable'
import { MachineStatusBadge } from './MachineStatusBadge'
import { MachinesTable } from './MachinesTable'
import { sampleMachines, sampleStatus } from './storyData'

const meta = {
  component: MachinesTable,
  subcomponents: { Button, DataTable, MachineStatusBadge },
} satisfies Meta<typeof MachinesTable>

export default meta
type Story = StoryObj<typeof meta>

export const Populated = {
  args: {
    machines: sampleMachines,
    onSelect: () => undefined,
    selectedIp: sampleMachines[0].ip,
    selectedStatus: sampleStatus,
  },
} satisfies Story

export const Empty = {
  args: {
    machines: [],
    onSelect: () => undefined,
    selectedIp: null,
    selectedStatus: null,
  },
} satisfies Story
