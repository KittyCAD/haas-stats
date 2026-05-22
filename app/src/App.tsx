import {
  Activity,
  AlertTriangle,
  Database,
  FileJson,
  Gauge,
  Network,
  RefreshCw,
  Server,
} from 'lucide-react'
import { useCallback, useEffect, useMemo, useState } from 'react'

import { fetchMachineDevices, fetchMachines, fetchMachineStatus } from './api'
import { AlarmList } from './components/AlarmList'
import { Badge } from './components/Badge'
import { Button } from './components/Button'
import { LoadingState } from './components/LoadingState'
import { MachineStatusBadge } from './components/MachineStatusBadge'
import { MachineSummaryCards } from './components/MachineSummaryCards'
import { MachinesTable } from './components/MachinesTable'
import { Panel } from './components/Panel'
import { StatusFieldGrid } from './components/StatusFieldGrid'
import { allAlarms, formatTimestamp, machineTitle, statusTone } from './lib/status'
import type { CachedMachine } from './api/generated/CachedMachine'
import type { MachineDevicesResponse } from './api/generated/MachineDevicesResponse'
import type { MachineStatusResponse } from './api/generated/MachineStatusResponse'

type AsyncState = 'idle' | 'loading' | 'ready' | 'error'

export default function App() {
  const [machines, setMachines] = useState<CachedMachine[]>([])
  const [machinesState, setMachinesState] = useState<AsyncState>('idle')
  const [machinesError, setMachinesError] = useState<string | null>(null)
  const [selectedIp, setSelectedIp] = useState<string | null>(null)
  const [devices, setDevices] = useState<MachineDevicesResponse | null>(null)
  const [status, setStatus] = useState<MachineStatusResponse | null>(null)
  const [detailState, setDetailState] = useState<AsyncState>('idle')
  const [detailError, setDetailError] = useState<string | null>(null)

  const selectedMachine = useMemo(
    () => machines.find((machine) => machine.ip === selectedIp) ?? machines[0] ?? null,
    [machines, selectedIp],
  )

  const loadMachines = useCallback(async () => {
    setMachinesState('loading')
    setMachinesError(null)
    try {
      const response = await fetchMachines()
      setMachines(response.machines)
      setMachinesState('ready')
      setSelectedIp((current) => current ?? response.machines[0]?.ip ?? null)
    } catch (err) {
      setMachinesState('error')
      setMachinesError(err instanceof Error ? err.message : String(err))
    }
  }, [])

  const loadDetail = useCallback(async (machine: CachedMachine | null) => {
    if (!machine) {
      setStatus(null)
      setDevices(null)
      return
    }
    setDetailState('loading')
    setDetailError(null)
    try {
      const [liveDevices, liveStatus] = await Promise.all([
        fetchMachineDevices(machine.ip, machine.port),
        fetchMachineStatus(machine.ip, machine.devices[0]?.name, machine.port),
      ])
      setDevices(liveDevices)
      setStatus(liveStatus)
      setDetailState('ready')
    } catch (err) {
      setStatus(null)
      setDevices(null)
      setDetailState('error')
      setDetailError(err instanceof Error ? err.message : String(err))
    }
  }, [])

  useEffect(() => {
    const id = window.setTimeout(() => void loadMachines(), 0)
    return () => window.clearTimeout(id)
  }, [loadMachines])

  useEffect(() => {
    const id = window.setTimeout(() => void loadDetail(selectedMachine), 0)
    return () => window.clearTimeout(id)
  }, [loadDetail, selectedMachine])

  const selectedDevice =
    status?.status.devices.find((device) => device.name === status.device) ?? status?.status.devices[0] ?? null
  const alarms = allAlarms(status)
  const tone = statusTone(status)

  return (
    <div className="min-h-screen bg-zinc-100 text-zinc-950 dark:bg-zinc-950 dark:text-zinc-50">
      <aside className="fixed inset-y-0 left-0 z-20 hidden w-64 border-r border-zinc-200/80 bg-white px-4 py-5 dark:border-zinc-800 dark:bg-zinc-950 lg:flex lg:flex-col">
        <div className="flex items-center gap-3">
          <Gauge aria-hidden="true" className="size-5" />
          <div>
            <strong className="block text-sm font-semibold">Haas Stats</strong>
            <span className="block text-xs text-zinc-500 dark:text-zinc-400">Local MTConnect monitor</span>
          </div>
        </div>
        <nav className="mt-8 flex flex-col gap-1" aria-label="Sections">
          <Button className="justify-start" href="#machines" variant="ghost">
            <Server aria-hidden="true" className="size-4" />
            Machines
          </Button>
          <Button className="justify-start" href="#status" variant="ghost">
            <Activity aria-hidden="true" className="size-4" />
            Status
          </Button>
          <Button className="justify-start" href="#alarms" variant="ghost">
            <AlertTriangle aria-hidden="true" className="size-4" />
            Alarms
          </Button>
          <Button className="justify-start" href="/openapi.json" variant="ghost">
            <FileJson aria-hidden="true" className="size-4" />
            OpenAPI
          </Button>
        </nav>
        <div className="mt-auto">
          <Badge tone={tone === 'alarm' ? 'danger' : tone === 'running' ? 'success' : 'info'}>
            <Network aria-hidden="true" className="size-3.5" />
            {machines.length} known
          </Badge>
        </div>
      </aside>

      <main className="min-h-screen p-4 lg:ml-64 lg:p-6">
        <header className="flex flex-col gap-4 pb-5 sm:flex-row sm:items-end sm:justify-between">
          <div className="min-w-0">
            <p className="text-xs font-semibold uppercase tracking-wide text-zinc-500 dark:text-zinc-400">
              Machine telemetry
            </p>
            <h1 className="mt-1 text-3xl font-semibold tracking-normal text-zinc-950 dark:text-zinc-50">
              Haas floor monitor
            </h1>
            <p className="mt-2 max-w-2xl text-sm leading-6 text-zinc-600 dark:text-zinc-300">
              Cached discovery, live MTConnect status, and alarms from the local network.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <Button href="/openapi.json" variant="secondary">
              <FileJson aria-hidden="true" className="size-4" />
              Schema
            </Button>
            <Button onClick={() => void loadMachines()} variant="primary">
              <RefreshCw aria-hidden="true" className="size-4" />
              Refresh
            </Button>
          </div>
        </header>

        <div className="space-y-4">
          {machinesError ? (
            <div className="rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-500/20 dark:bg-red-500/10 dark:text-red-200">
              {machinesError}
            </div>
          ) : null}
          {detailError ? (
            <div className="rounded-lg border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-800 dark:border-amber-500/20 dark:bg-amber-500/10 dark:text-amber-200">
              {detailError}
            </div>
          ) : null}

          <MachineSummaryCards machines={machines} selectedStatus={status} />

          <section className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_minmax(420px,0.9fr)]">
            <Panel
              actions={machinesState === 'loading' ? <LoadingState label="Refreshing" /> : null}
              eyebrow="Discovery cache"
              title="Machines"
            >
              <div id="machines">
                <MachinesTable
                  machines={machines}
                  onSelect={(machine) => setSelectedIp(machine.ip)}
                  selectedIp={selectedMachine?.ip ?? null}
                  selectedStatus={status}
                />
              </div>
            </Panel>

            <Panel
              actions={status ? <MachineStatusBadge tone={tone} /> : detailState === 'loading' ? <LoadingState label="Polling" /> : null}
              eyebrow={selectedMachine?.endpoint}
              title={selectedMachine ? machineTitle(selectedMachine) : 'Machine detail'}
            >
              {!selectedMachine ? (
                <div className="flex min-h-52 flex-col items-center justify-center gap-3 rounded-lg border border-dashed border-zinc-300 p-8 text-center text-zinc-500 dark:border-zinc-700 dark:text-zinc-400">
                  <Database aria-hidden="true" className="size-6" />
                  <p className="text-sm leading-6">Select a discovered Haas machine to inspect live status.</p>
                </div>
              ) : selectedDevice ? (
                <div className="space-y-6" id="status">
                  <div className="grid gap-3 rounded-lg border border-zinc-200/80 bg-zinc-50 p-3 sm:grid-cols-3 dark:border-zinc-800 dark:bg-zinc-900/60">
                    <div className="min-w-0">
                      <span className="block text-xs font-medium uppercase tracking-wide text-zinc-500 dark:text-zinc-400">
                        Sender
                      </span>
                      <strong className="mt-1 block truncate text-sm text-zinc-950 dark:text-zinc-50">
                        {status?.status.sender ?? devices?.endpoint ?? 'Unavailable'}
                      </strong>
                    </div>
                    <div className="min-w-0">
                      <span className="block text-xs font-medium uppercase tracking-wide text-zinc-500 dark:text-zinc-400">
                        Instance
                      </span>
                      <strong className="mt-1 block truncate text-sm tabular-nums text-zinc-950 dark:text-zinc-50">
                        {status?.status.instance_id ?? selectedMachine.instance_id}
                      </strong>
                    </div>
                    <div className="min-w-0">
                      <span className="block text-xs font-medium uppercase tracking-wide text-zinc-500 dark:text-zinc-400">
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
                <p className="text-sm leading-6 text-zinc-500 dark:text-zinc-400">
                  No live status loaded for this machine yet.
                </p>
              )}
            </Panel>
          </section>
        </div>
      </main>
    </div>
  )
}
