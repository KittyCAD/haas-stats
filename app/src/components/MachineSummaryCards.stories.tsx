import type { Meta, StoryObj } from '@storybook/react-vite'

import { MachineSummaryCards } from './MachineSummaryCards'
import { sampleMachines, sampleStatus } from './storyData'
import { StatCard } from './StatCard'

const meta = {
  component: MachineSummaryCards,
  subcomponents: { StatCard },
} satisfies Meta<typeof MachineSummaryCards>

export default meta
type Story = StoryObj<typeof meta>

export const WithStatus = {
  args: {
    machines: sampleMachines,
    selectedStatus: sampleStatus,
  },
} satisfies Story
