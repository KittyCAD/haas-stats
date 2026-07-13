import type { MouseEvent } from 'react'
import { ArrowLeft, Clock3, History, Wrench } from 'lucide-react'

import { Badge } from '../components/Badge'
import { Button } from '../components/Button'
import { DataTable, type DataTableColumn } from '../components/DataTable'
import { LoadingState } from '../components/LoadingState'
import { Panel } from '../components/Panel'
import type { CachedMachine } from '../api/generated/CachedMachine'
import type { DeviceEventLog } from '../api/generated/DeviceEventLog'
import type { EventLogEntry } from '../api/generated/EventLogEntry'
import type { MachineEventsResponse } from '../api/generated/MachineEventsResponse'
import type { AsyncState } from '../lib/asyncState'
import { machinePath, machineToolsPath } from '../lib/routing'
import { formatTimestamp, machineTitle } from '../lib/status'

type EventColumnId = 'index' | 'event_id' | 'message' | 'timestamp'

const eventColumns: readonly DataTableColumn<EventLogEntry, EventColumnId>[] = [
  {
    id: 'index',
    header: '#',
    renderCell: (event) => <span className="font-mono text-sm tabular-nums">{event.index}</span>,
    cellClassName: 'w-16 text-zinc-500 dark:text-zinc-400',
  },
  {
    id: 'event_id',
    header: 'Haas id',
    renderCell: (event) => (
      <span className="font-mono text-sm tabular-nums">{event.event_id ?? 'Unavailable'}</span>
    ),
  },
  {
    id: 'message',
    header: 'Event',
    renderCell: (event) => <span className="font-medium text-zinc-950 dark:text-zinc-50">{event.message}</span>,
  },
  {
    id: 'timestamp',
    header: 'Timestamp',
    renderCell: (event) => formatTimestamp(event.timestamp),
  },
]

export function MachineEventsPage({
  events,
  eventsError,
  eventsState,
  ip,
  machine,
  onNavigate,
}: {
  events: MachineEventsResponse | null
  eventsError: string | null
  eventsState: AsyncState
  ip: string
  machine: CachedMachine | null
  onNavigate: (event: MouseEvent<HTMLAnchorElement>, path: string) => void
}) {
  const eventLog = selectedEventLog(events)
  const title = machine ? machineTitle(machine) : ip
  const endpoint = events?.endpoint ?? machine?.endpoint ?? `http://${ip}`

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <Button href={machinePath(ip)} onClick={(event: MouseEvent<HTMLAnchorElement>) => onNavigate(event, machinePath(ip))} variant="ghost">
          <ArrowLeft aria-hidden="true" className="size-4" />
          Status
        </Button>
        <div className="flex items-center gap-2">
          <Button
            href={machineToolsPath(ip)}
            onClick={(event: MouseEvent<HTMLAnchorElement>) => onNavigate(event, machineToolsPath(ip))}
            variant="secondary"
          >
            <Wrench aria-hidden="true" className="size-4" />
            Tools
          </Button>
          {eventsState === 'loading' ? <LoadingState label="Polling events" /> : null}
        </div>
      </div>

      {eventsError ? (
        <div className="rounded-lg border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-800 dark:border-amber-500/20 dark:bg-amber-500/10 dark:text-amber-200">
          {eventsError}
        </div>
      ) : null}

      <Panel
        actions={
          eventLog ? (
            <Badge tone={eventLog.events.length > 0 ? 'info' : 'neutral'}>
              <History aria-hidden="true" className="size-3.5" />
              {eventLog.events.length} events
            </Badge>
          ) : null
        }
        eyebrow={endpoint}
        title={`${title} recent events`}
      >
        {eventLog ? (
          <div className="space-y-5">
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
              <EventMetric label="Events" value={eventLog.events.length} />
              <EventMetric label="Observed" value={formatTimestamp(eventLog.observed_at)} />
              <EventMetric label="Sequence" value={eventLog.sequence ?? 'Unavailable'} />
              <EventMetric label="Device" value={eventLog.name} />
            </div>

            {eventLog.notes.length > 0 ? (
              <div className="space-y-2 rounded-lg border border-sky-200 bg-sky-50 px-4 py-3 text-sm leading-6 text-sky-900 dark:border-sky-500/20 dark:bg-sky-500/10 dark:text-sky-100">
                {eventLog.notes.map((note) => (
                  <p key={note}>{note}</p>
                ))}
              </div>
            ) : null}

            <DataTable
              ariaLabel={`${eventLog.name} recent events`}
              columns={eventColumns}
              emptyContent="No recent events are reported by this machine."
              getRowKey={(event) => `${event.index}:${event.event_id ?? 'unknown'}:${event.timestamp}:${event.message}`}
              rows={eventLog.events}
            />
          </div>
        ) : eventsState === 'loading' ? (
          <LoadingState label="Loading recent events" />
        ) : (
          <div className="flex min-h-52 flex-col items-center justify-center gap-3 rounded-lg border border-dashed border-zinc-300 p-8 text-center text-zinc-500 dark:border-zinc-700 dark:text-zinc-400">
            <Clock3 aria-hidden="true" className="size-6" />
            <p className="text-sm leading-6">No recent event log loaded for this machine yet.</p>
          </div>
        )}
      </Panel>
    </div>
  )
}

function selectedEventLog(response: MachineEventsResponse | null): DeviceEventLog | null {
  if (!response) return null
  return response.events.devices.find((device) => device.name === response.device) ?? response.events.devices[0] ?? null
}

function EventMetric({ label, value }: { label: string; value: number | string }) {
  return (
    <div className="min-w-0 rounded-lg border border-zinc-200/80 bg-zinc-50 p-3 dark:border-zinc-800 dark:bg-zinc-900/60">
      <span className="block text-xs font-medium uppercase text-zinc-500 dark:text-zinc-400">{label}</span>
      <strong className="mt-1 block truncate text-sm tabular-nums text-zinc-950 dark:text-zinc-50">{value}</strong>
    </div>
  )
}
