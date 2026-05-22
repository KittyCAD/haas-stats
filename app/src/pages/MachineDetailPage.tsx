import type { MouseEvent } from 'react'
import { ArrowLeft, Database } from 'lucide-react'

import { AlarmList } from '../components/AlarmList'
import { Button } from '../components/Button'
import { LoadingState } from '../components/LoadingState'
import { MachineStatusBadge } from '../components/MachineStatusBadge'
import { MachineSummaryCards } from '../components/MachineSummaryCards'
import { Panel } from '../components/Panel'
import { StatusFieldGrid } from '../components/StatusFieldGrid'
import type { CachedMachine } from '../api/generated/CachedMachine'
import type { MachineDevicesResponse } from '../api/generated/MachineDevicesResponse'
import type { MachineStatusResponse } from '../api/generated/MachineStatusResponse'
import type { AsyncState } from '../lib/asyncState'
import { allAlarms, formatTimestamp, machineTitle, statusTone } from '../lib/status'

export function MachineDetailPage({
  detailError,
  detailState,
  devices,
  ip,
  machine,
  machines,
  onNavigate,
  status,
}: {
  detailError: string | null
  detailState: AsyncState
  devices: MachineDevicesResponse | null
  ip: string
  machine: CachedMachine | null
  machines: CachedMachine[]
  onNavigate: (event: MouseEvent<HTMLAnchorElement>, path: string) => void
  status: MachineStatusResponse | null
}) {
  const selectedDevice =
    status?.status.devices.find((device) => device.name === status.device) ?? status?.status.devices[0] ?? null
  const alarms = allAlarms(status)
  const tone = statusTone(status)
  const title = machine ? machineTitle(machine) : ip
  const endpoint = status?.endpoint ?? devices?.endpoint ?? machine?.endpoint ?? `http://${ip}`

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-3">
        <Button href="/" onClick={(event: MouseEvent<HTMLAnchorElement>) => onNavigate(event, '/')} variant="ghost">
          <ArrowLeft aria-hidden="true" className="size-4" />
          Machines
        </Button>
        {detailState === 'loading' ? <LoadingState label="Polling" /> : null}
      </div>

      {detailError ? (
        <div className="rounded-lg border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-800 dark:border-amber-500/20 dark:bg-amber-500/10 dark:text-amber-200">
          {detailError}
        </div>
      ) : null}

      <MachineSummaryCards machines={machines} selectedStatus={status} />

      <Panel
        actions={status ? <MachineStatusBadge tone={tone} /> : null}
        eyebrow={endpoint}
        title={title}
      >
        {selectedDevice ? (
          <div className="space-y-6" id="status">
            <div className="grid gap-3 rounded-lg border border-zinc-200/80 bg-zinc-50 p-3 sm:grid-cols-3 dark:border-zinc-800 dark:bg-zinc-900/60">
              <div className="min-w-0">
                <span className="block text-xs font-medium uppercase text-zinc-500 dark:text-zinc-400">
                  Sender
                </span>
                <strong className="mt-1 block truncate text-sm text-zinc-950 dark:text-zinc-50">
                  {status?.status.sender ?? 'Unavailable'}
                </strong>
              </div>
              <div className="min-w-0">
                <span className="block text-xs font-medium uppercase text-zinc-500 dark:text-zinc-400">
                  Instance
                </span>
                <strong className="mt-1 block truncate text-sm tabular-nums text-zinc-950 dark:text-zinc-50">
                  {status?.status.instance_id ?? machine?.instance_id ?? 'Unavailable'}
                </strong>
              </div>
              <div className="min-w-0">
                <span className="block text-xs font-medium uppercase text-zinc-500 dark:text-zinc-400">
                  Created
                </span>
                <strong className="mt-1 block truncate text-sm text-zinc-950 dark:text-zinc-50">
                  {formatTimestamp(status?.status.creation_time)}
                </strong>
              </div>
            </div>

            <section>
              <h3 className="mb-3 text-sm font-semibold text-zinc-950 dark:text-zinc-50">Summary</h3>
              <StatusFieldGrid fields={selectedDevice.summary} />
            </section>
            <section>
              <h3 className="mb-3 text-sm font-semibold text-zinc-950 dark:text-zinc-50">Cycle</h3>
              <StatusFieldGrid fields={selectedDevice.cycle} />
            </section>
            <section>
              <h3 className="mb-3 text-sm font-semibold text-zinc-950 dark:text-zinc-50">Production</h3>
              <StatusFieldGrid fields={selectedDevice.production} />
            </section>
            <section>
              <h3 className="mb-3 text-sm font-semibold text-zinc-950 dark:text-zinc-50">Overrides</h3>
              <StatusFieldGrid fields={selectedDevice.overrides} />
            </section>
            <section>
              <h3 className="mb-3 text-sm font-semibold text-zinc-950 dark:text-zinc-50">Spindle</h3>
              <StatusFieldGrid fields={selectedDevice.spindle} />
            </section>
            <section id="alarms">
              <h3 className="mb-3 text-sm font-semibold text-zinc-950 dark:text-zinc-50">Alarms</h3>
              <AlarmList alarms={alarms} />
            </section>
          </div>
        ) : detailState === 'loading' ? (
          <LoadingState label="Loading machine status" />
        ) : (
          <div className="flex min-h-52 flex-col items-center justify-center gap-3 rounded-lg border border-dashed border-zinc-300 p-8 text-center text-zinc-500 dark:border-zinc-700 dark:text-zinc-400">
            <Database aria-hidden="true" className="size-6" />
            <p className="text-sm leading-6">No live status loaded for this machine yet.</p>
          </div>
        )}
      </Panel>
    </div>
  )
}
