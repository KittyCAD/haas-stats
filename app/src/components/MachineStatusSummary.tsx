import { AlertTriangle } from 'lucide-react'

import type { MachineStatusResponse } from '../api/generated/MachineStatusResponse'
import type { AsyncState } from '../lib/asyncState'
import { activityTone, alarmCount } from '../lib/status'
import { Badge } from './Badge'
import { MachineStatusBadge } from './MachineStatusBadge'

export function MachineStatusSummary({
  error,
  state = 'idle',
  status,
}: {
  error?: string | null
  state?: AsyncState
  status: MachineStatusResponse | null | undefined
}) {
  const alarms = alarmCount(status)
  const tone = state === 'error' && !status ? 'unavailable' : activityTone(status)

  return (
    <div className="flex min-w-36 flex-wrap items-center gap-2" title={error ?? undefined}>
      <MachineStatusBadge tone={tone} />
      {alarms > 0 ? <AlarmCountBadge count={alarms} /> : null}
    </div>
  )
}

function AlarmCountBadge({ count }: { count: number }) {
  return (
    <Badge tone="danger">
      <AlertTriangle aria-hidden="true" size={13} />
      {count} {count === 1 ? 'alarm' : 'alarms'}
    </Badge>
  )
}
