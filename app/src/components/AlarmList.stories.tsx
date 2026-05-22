import type { Meta, StoryObj } from '@storybook/react-vite'

import { AlarmList } from './AlarmList'
import { sampleAlarms } from './storyData'

const meta = {
  component: AlarmList,
} satisfies Meta<typeof AlarmList>

export default meta
type Story = StoryObj<typeof meta>

export const Active = {
  args: {
    alarms: sampleAlarms,
  },
} satisfies Story

export const Empty = {
  args: {
    alarms: [],
  },
} satisfies Story
