import type { Meta, StoryObj } from '@storybook/react-vite'

import { LoadingState } from './LoadingState'

const meta = {
  component: LoadingState,
} satisfies Meta<typeof LoadingState>

export default meta
type Story = StoryObj<typeof meta>

export const Polling = {
  args: {
    label: 'Polling',
  },
} satisfies Story
