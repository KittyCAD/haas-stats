import type { Meta, StoryObj } from '@storybook/react-vite'
import { FileJson, RefreshCw } from 'lucide-react'

import { Button } from './Button'

const meta = {
  component: Button,
} satisfies Meta<typeof Button>

export default meta
type Story = StoryObj<typeof meta>

export const Variants = {
  args: {
    children: 'Refresh',
  },
  render: () => (
    <div className="flex flex-wrap items-center gap-3">
      <Button variant="primary">
        <RefreshCw aria-hidden="true" className="size-4" />
        Refresh
      </Button>
      <Button variant="secondary">
        <FileJson aria-hidden="true" className="size-4" />
        Schema
      </Button>
      <Button variant="ghost">Ghost</Button>
      <Button variant="danger">Stop</Button>
      <Button variant="link">Inline link</Button>
    </div>
  ),
} satisfies Story
