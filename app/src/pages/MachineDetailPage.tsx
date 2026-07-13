import type { MouseEvent } from 'react'
import { ArrowLeft, Database, History, Wrench } from 'lucide-react'

import { AlarmList } from '../components/AlarmList'
import { Button } from '../components/Button'
import { LoadingState } from '../components/LoadingState'
import { MachineStatusSummary } from '../components/MachineStatusSummary'
import { Panel } from '../components/Panel'
import { StatusFieldGrid } from '../components/StatusFieldGrid'
import type { CachedMachine } from '../api/generated/CachedMachine'
import type { MachineDevicesResponse } from '../api/generated/MachineDevicesResponse'
import type { MachineStatusResponse } from '../api/generated/MachineStatusResponse'
import type { AsyncState } from '../lib/asyncState'
import { machineEventsPath, machineToolsPath } from '../lib/routing'
import { allAlarms, formatTimestamp, machineTitle } from '../lib/status'

export function MachineDetailPage({
  detailError,
  detailState,
  devices,
  ip,
  machine,
  onNavigate,
  status,
}: {
  detailError: string | null
  detailState: AsyncState
  devices: MachineDevicesResponse | null
  ip: string
  machine: CachedMachine | null
  onNavigate: (event: MouseEvent<HTMLAnchorElement>, path: string) => void
  status: MachineStatusResponse | null
}) {
  const selectedDevice =
    status?.status.devices.find((device) => device.name === status.device) ?? status?.status.devices[0] ?? null
  const cachedDevice = devices?.devices[0] ?? machine?.devices[0] ?? null
  const alarms = allAlarms(status)
  const title = machine ? machineTitle(machine) : ip
  const endpoint = status?.endpoint ?? devices?.endpoint ?? machine?.endpoint ?? `http://${ip}`

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-3">
        <Button href="/" onClick={(event: MouseEvent<HTMLAnchorElement>) => onNavigate(event, '/')} variant="ghost">
          <ArrowLeft aria-hidden="true" className="size-4" />
          Machines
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
          <Button
            href={machineEventsPath(ip)}
            onClick={(event: MouseEvent<HTMLAnchorElement>) => onNavigate(event, machineEventsPath(ip))}
            variant="secondary"
          >
            <History aria-hidden="true" className="size-4" />
            Events
          </Button>
          {detailState === 'loading' ? <LoadingState label="Polling" /> : null}
        </div>
      </div>

      {detailError ? (
        <div className="rounded-lg border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-800 dark:border-amber-500/20 dark:bg-amber-500/10 dark:text-amber-200">
          {detailError}
        </div>
      ) : null}

      <Panel
        actions={status ? <MachineStatusSummary state={detailState} status={status} /> : null}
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
        ) : detailState === 'loading' && !cachedDevice ? (
          <LoadingState label="Loading machine status" />
        ) : cachedDevice ? (
          <div className="space-y-4" id="status">
            <div className="flex items-start gap-3 rounded-lg border border-zinc-200/80 bg-zinc-50 p-4 dark:border-zinc-800 dark:bg-zinc-900/60">
              <Database aria-hidden="true" className="mt-0.5 size-5 text-zinc-500 dark:text-zinc-400" />
              <div className="min-w-0">
                <h3 className="text-sm font-semibold text-zinc-950 dark:text-zinc-50">Cached machine identity</h3>
                <p className="mt-1 text-sm leading-6 text-zinc-600 dark:text-zinc-300">
                  Live MTConnect status is unavailable. Showing the last discovered device identity.
                </p>
              </div>
            </div>
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
              <IdentityField label="Device" value={cachedDevice.name} />
              <IdentityField label="Model" value={cachedDevice.model} />
              <IdentityField label="Serial" value={cachedDevice.serial_number} />
              <IdentityField label="Software" value={cachedDevice.software_version} />
              <IdentityField label="UUID" value={cachedDevice.uuid} />
              <IdentityField label="Sender" value={machine?.sender} />
              <IdentityField label="Instance" value={machine?.instance_id} />
              <IdentityField label="Version" value={machine?.version} />
            </div>
          </div>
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

function IdentityField({ label, value }: { label: string; value: number | string | null | undefined }) {
  return (
    <div className="min-w-0 rounded-lg border border-zinc-200/80 bg-white p-3 dark:border-zinc-800 dark:bg-zinc-950">
      <span className="block text-xs font-medium uppercase text-zinc-500 dark:text-zinc-400">{label}</span>
      <strong className="mt-1 block truncate text-sm text-zinc-950 dark:text-zinc-50">{value ?? 'Unavailable'}</strong>
    </div>
  )
}
