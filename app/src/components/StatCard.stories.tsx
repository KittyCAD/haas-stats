import type { Meta, StoryObj } from '@storybook/react-vite'
import { Server } from 'lucide-react'

import { StatCard } from './StatCard'

const meta = {
  component: StatCard,
} satisfies Meta<typeof StatCard>

export default meta
type Story = StoryObj<typeof meta>

export const Basic = {
  args: {
    icon: <Server className="size-4" />,
    label: 'Machines',
    meta: 'Cached discovery entries',
    value: 3,
  },
} satisfies Story
