import type { Meta, StoryObj } from '@storybook/react-vite'

import { Badge } from './Badge'
import { MachineStatusBadge } from './MachineStatusBadge'

const meta = {
  component: MachineStatusBadge,
  subcomponents: { Badge },
} satisfies Meta<typeof MachineStatusBadge>

export default meta
type Story = StoryObj<typeof meta>

export const Tones = {
  args: {
    tone: 'running',
  },
  render: () => (
    <div className="flex flex-wrap gap-2">
      <MachineStatusBadge tone="running" />
      <MachineStatusBadge tone="idle" />
      <MachineStatusBadge tone="alarm" />
      <MachineStatusBadge tone="unavailable" />
      <MachineStatusBadge tone="unknown" />
    </div>
  ),
} satisfies Story
