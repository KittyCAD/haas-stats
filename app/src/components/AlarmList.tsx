import { AlertTriangle } from 'lucide-react'

import type { AlarmStatus } from '../api/generated/AlarmStatus'
import { formatTimestamp } from '../lib/status'

export function AlarmList({ alarms }: { alarms: AlarmStatus[] }) {
  if (alarms.length === 0) {
    return <p className="text-sm leading-6 text-zinc-500 dark:text-zinc-400">No active alarms reported.</p>
  }

  return (
    <div className="space-y-3">
      {alarms.map((alarm) => (
        <article
          className="flex gap-3 rounded-lg border border-red-200 bg-red-50 p-3 text-red-950 dark:border-red-500/20 dark:bg-red-500/10 dark:text-red-100"
          key={`${alarm.alarm_number}:${alarm.timestamp}`}
        >
          <AlertTriangle aria-hidden="true" className="mt-0.5 size-4 shrink-0" />
          <div className="min-w-0">
            <div className="text-sm font-semibold">Alarm {alarm.alarm_number}</div>
            <div className="mt-0.5 text-sm leading-6">{alarm.text || 'No alarm text reported'}</div>
            <div className="mt-1 text-xs text-red-700 dark:text-red-300">{formatTimestamp(alarm.timestamp)}</div>
          </div>
        </article>
      ))}
    </div>
  )
}
