import type { Meta, StoryObj } from '@storybook/react-vite'
import { fn } from 'storybook/test'

import { ToolQrDialog } from './ToolQrDialog'

const meta = {
  component: ToolQrDialog,
  parameters: {
    layout: 'fullscreen',
  },
} satisfies Meta<typeof ToolQrDialog>

export default meta
type Story = StoryObj<typeof meta>

export const ToolNumber = {
  args: {
    onClose: fn(),
    value: 'T12',
  },
} satisfies Story
