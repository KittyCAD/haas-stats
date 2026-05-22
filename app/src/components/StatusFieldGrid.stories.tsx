import type { Meta, StoryObj } from '@storybook/react-vite'

import { sampleFields } from './storyData'
import { StatusFieldGrid } from './StatusFieldGrid'

const meta = {
  component: StatusFieldGrid,
} satisfies Meta<typeof StatusFieldGrid>

export default meta
type Story = StoryObj<typeof meta>

export const Populated = {
  args: {
    fields: sampleFields,
  },
} satisfies Story

export const Empty = {
  args: {
    fields: [],
  },
} satisfies Story
