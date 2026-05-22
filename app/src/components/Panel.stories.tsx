import type { Meta, StoryObj } from '@storybook/react-vite'

import { Badge } from './Badge'
import { Panel } from './Panel'

const meta = {
  component: Panel,
  subcomponents: { Badge },
} satisfies Meta<typeof Panel>

export default meta
type Story = StoryObj<typeof meta>

export const Basic = {
  args: {
    actions: <Badge tone="success">Online</Badge>,
    children: <p className="text-sm leading-6 text-zinc-600 dark:text-zinc-300">Live MTConnect fields appear here.</p>,
    eyebrow: 'Machine detail',
    title: 'VF-3SSYT',
  },
} satisfies Story
