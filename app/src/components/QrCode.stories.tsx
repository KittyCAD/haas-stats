import type { Meta, StoryObj } from '@storybook/react-vite'

import { QrCode } from './QrCode'

const meta = {
  component: QrCode,
} satisfies Meta<typeof QrCode>

export default meta
type Story = StoryObj<typeof meta>

export const ToolNumber = {
  args: {
    value: 'T12',
  },
} satisfies Story
