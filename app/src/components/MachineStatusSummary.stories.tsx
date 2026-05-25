import type { Meta, StoryObj } from '@storybook/react-vite'

import type { MachineStatusResponse } from '../api/generated/MachineStatusResponse'
import { sampleAlarms, sampleStatus } from './storyData'
import { MachineStatusBadge } from './MachineStatusBadge'
import { MachineStatusSummary } from './MachineStatusSummary'

const alarmStatus = {
  ...sampleStatus,
  status: {
    ...sampleStatus.status,
    devices: [
      {
        ...sampleStatus.status.devices[0],
        alarms: sampleAlarms,
      },
    ],
  },
} satisfies MachineStatusResponse

const meta = {
  component: MachineStatusSummary,
  subcomponents: { MachineStatusBadge },
} satisfies Meta<typeof MachineStatusSummary>

export default meta
type Story = StoryObj<typeof meta>

export const States = {
  args: {
    status: sampleStatus,
  },
  render: () => (
    <div className="flex flex-col items-start gap-3">
      <MachineStatusSummary state="ready" status={sampleStatus} />
      <MachineStatusSummary state="ready" status={alarmStatus} />
      <MachineStatusSummary error="Connection timed out" state="error" status={null} />
      <MachineStatusSummary state="loading" status={null} />
    </div>
  ),
} satisfies Story
