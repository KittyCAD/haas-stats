import { Activity, AlertTriangle, CircleHelp, CirclePause, WifiOff } from 'lucide-react'

import { Badge } from './Badge'
import { statusLabel, type MachineStatusTone } from '../lib/status'

const toneMap: Record<MachineStatusTone, 'neutral' | 'info' | 'success' | 'warning' | 'danger'> = {
  alarm: 'danger',
  idle: 'warning',
  running: 'success',
  unavailable: 'neutral',
  unknown: 'info',
}

const iconMap = {
  alarm: AlertTriangle,
  idle: CirclePause,
  running: Activity,
  unavailable: WifiOff,
  unknown: CircleHelp,
} satisfies Record<MachineStatusTone, typeof Activity>

export function MachineStatusBadge({ tone }: { tone: MachineStatusTone }) {
  const Icon = iconMap[tone]
  return (
    <Badge tone={toneMap[tone]}>
      <Icon aria-hidden="true" size={13} />
      {statusLabel(tone)}
    </Badge>
  )
}
