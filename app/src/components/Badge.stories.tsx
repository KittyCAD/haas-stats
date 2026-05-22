import type { Meta, StoryObj } from '@storybook/react-vite'
import { Activity, AlertTriangle } from 'lucide-react'

import { Badge } from './Badge'

const meta = {
  component: Badge,
} satisfies Meta<typeof Badge>

export default meta
type Story = StoryObj<typeof meta>

export const Tones = {
  args: {
    children: 'Cached',
  },
  render: () => (
    <div className="flex flex-wrap gap-2">
      <Badge>Cached</Badge>
      <Badge tone="info">Known</Badge>
      <Badge tone="success">
        <Activity aria-hidden="true" className="size-3.5" />
        Running
      </Badge>
      <Badge tone="warning">Idle</Badge>
      <Badge tone="danger">
        <AlertTriangle aria-hidden="true" className="size-3.5" />
        Alarm
      </Badge>
    </div>
  ),
} satisfies Story
