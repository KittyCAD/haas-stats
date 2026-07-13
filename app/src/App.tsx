import type { MouseEvent } from 'react'
import { Activity, AlertTriangle, Gauge, History, Network, Server, Wrench } from 'lucide-react'
import { useCallback, useEffect, useMemo, useRef, useState } from 'react'

import { fetchMachineDevices, fetchMachineEvents, fetchMachines, fetchMachineStatus, fetchMachineTools, triggerDiscoveryScan } from './api'
import { Badge } from './components/Badge'
import { Button } from './components/Button'
import type { CachedMachine } from './api/generated/CachedMachine'
import type { DiscoveryScanResponse } from './api/generated/DiscoveryScanResponse'
import type { MachineDevicesResponse } from './api/generated/MachineDevicesResponse'
import type { MachineEventsResponse } from './api/generated/MachineEventsResponse'
import type { MachineStatusResponse } from './api/generated/MachineStatusResponse'
import type { MachineToolsResponse } from './api/generated/MachineToolsResponse'
import type { AsyncState } from './lib/asyncState'
import { machineEventsPath, machinePath, machineToolsPath, parseAppRoute, type AppRoute } from './lib/routing'
import { machineStatusKey, statusTone, type MachineStatusEntry, type MachineStatusMap } from './lib/status'
import { MachineDetailPage } from './pages/MachineDetailPage'
import { MachineEventsPage } from './pages/MachineEventsPage'
import { MachineToolPage } from './pages/MachineToolPage'
import { MachineToolsPage } from './pages/MachineToolsPage'
import { MachinesPage } from './pages/MachinesPage'

const MACHINE_REFRESH_MS = 15_000
const DETAIL_REFRESH_MS = 5_000

export default function App() {
  const [route, setRoute] = useState<AppRoute>(() => parseAppRoute(window.location.pathname))
  const [machines, setMachines] = useState<CachedMachine[]>([])
  const [machinesState, setMachinesState] = useState<AsyncState>('idle')
  const [machinesError, setMachinesError] = useState<string | null>(null)
  const [discoveryState, setDiscoveryState] = useState<AsyncState>('idle')
  const [discoveryError, setDiscoveryError] = useState<string | null>(null)
  const [discoveryReport, setDiscoveryReport] = useState<DiscoveryScanResponse | null>(null)
  const [devices, setDevices] = useState<MachineDevicesResponse | null>(null)
  const [status, setStatus] = useState<MachineStatusResponse | null>(null)
  const [tools, setTools] = useState<MachineToolsResponse | null>(null)
  const [events, setEvents] = useState<MachineEventsResponse | null>(null)
  const [machineStatuses, setMachineStatuses] = useState<MachineStatusMap>({})
  const [detailState, setDetailState] = useState<AsyncState>('idle')
  const [detailError, setDetailError] = useState<string | null>(null)
  const [toolsState, setToolsState] = useState<AsyncState>('idle')
  const [toolsError, setToolsError] = useState<string | null>(null)
  const [eventsState, setEventsState] = useState<AsyncState>('idle')
  const [eventsError, setEventsError] = useState<string | null>(null)
  const machineStatusRequestId = useRef(0)
  const detailRequestId = useRef(0)
  const toolsRequestId = useRef(0)
  const eventsRequestId = useRef(0)

  const selectedIp =
    route.page === 'machine' ||
    route.page === 'machine_tools' ||
    route.page === 'machine_tool' ||
    route.page === 'machine_events'
      ? route.ip
      : null
  const selectedMachine = useMemo(
    () => machines.find((machine) => machine.ip === selectedIp) ?? null,
    [machines, selectedIp],
  )
  const canLoadDetail =
    !selectedIp || selectedMachine !== null || machinesState === 'ready' || machinesState === 'error'
  const tone = statusTone(status)

  const navigate = useCallback((event: MouseEvent<HTMLAnchorElement>, path: string) => {
    if (!shouldHandleNavigation(event)) return

    event.preventDefault()
    const url = new URL(path, window.location.href)
    window.history.pushState(null, '', `${url.pathname}${url.search}${url.hash}`)
    setRoute(parseAppRoute(url.pathname))

    if (url.hash) {
      window.setTimeout(() => document.querySelector(url.hash)?.scrollIntoView({ block: 'start' }), 0)
    } else {
      window.scrollTo({ top: 0 })
    }
  }, [])

  const loadMachines = useCallback(async () => {
    setMachinesState('loading')
    setMachinesError(null)
    try {
      const response = await fetchMachines()
      setMachines(response.machines)
      setMachinesState('ready')
    } catch (err) {
      setMachinesState('error')
      setMachinesError(errorMessage(err))
    }
  }, [])

  const rescanDiscovery = useCallback(async () => {
    setDiscoveryState('loading')
    setDiscoveryError(null)
    try {
      const response = await triggerDiscoveryScan()
      setMachines(response.machines)
      setDiscoveryReport(response)
      setDiscoveryState('ready')
    } catch (err) {
      setDiscoveryState('error')
      setDiscoveryError(errorMessage(err))
    }
  }, [])

  const loadMachineStatuses = useCallback(async (machinesToLoad: CachedMachine[]) => {
    const requestId = machineStatusRequestId.current + 1
    machineStatusRequestId.current = requestId

    if (machinesToLoad.length === 0) {
      setMachineStatuses({})
      return
    }

    setMachineStatuses((previous) => {
      const next: MachineStatusMap = {}
      for (const machine of machinesToLoad) {
        const key = machineStatusKey(machine)
        next[key] = {
          error: null,
          state: 'loading',
          status: previous[key]?.status ?? null,
        }
      }
      return next
    })

    const entries = await Promise.all(
      machinesToLoad.map(async (machine): Promise<[string, MachineStatusEntry]> => {
        const key = machineStatusKey(machine)
        try {
          const response = await fetchMachineStatus(machine.ip, machine.devices[0]?.name, machine.port)
          return [key, { error: null, state: 'ready', status: response }]
        } catch (err) {
          return [key, { error: errorMessage(err), state: 'error', status: null }]
        }
      }),
    )
    if (machineStatusRequestId.current !== requestId) return

    const next: MachineStatusMap = {}
    for (const [key, entry] of entries) {
      next[key] = entry
    }
    setMachineStatuses(next)
  }, [])

  const loadDetail = useCallback(async (ip: string | null, machine: CachedMachine | null) => {
    const requestId = detailRequestId.current + 1
    detailRequestId.current = requestId

    if (!ip) {
      setStatus(null)
      setDevices(null)
      setDetailState('idle')
      setDetailError(null)
      return
    }

    setDetailState('loading')
    setDetailError(null)

    const cachedDevices: MachineDevicesResponse | null = machine
      ? {
          devices: machine.devices,
          endpoint: machine.endpoint,
          ip,
          port: machine.port,
        }
      : null

    if (cachedDevices) {
      setDevices(cachedDevices)
    }

    const [liveDevices, liveStatus] = await Promise.allSettled([
      cachedDevices ? Promise.resolve(cachedDevices) : fetchMachineDevices(ip, machine?.port),
      fetchMachineStatus(ip, machine?.devices[0]?.name, machine?.port),
    ])
    if (detailRequestId.current !== requestId) return

    const errors: string[] = []

    if (liveDevices.status === 'fulfilled') {
      setDevices(liveDevices.value)
    } else {
      setDevices(cachedDevices)
      errors.push(`Device list unavailable: ${errorMessage(liveDevices.reason)}`)
    }

    if (liveStatus.status === 'fulfilled') {
      const statusResponse = liveStatus.value
      setStatus(statusResponse)
      setMachineStatuses((previous) => ({
        ...previous,
        [machineStatusKey(statusResponse)]: {
          error: null,
          state: 'ready',
          status: statusResponse,
        },
      }))
    } else {
      const statusError = errorMessage(liveStatus.reason)
      setStatus(null)
      if (machine) {
        setMachineStatuses((previous) => ({
          ...previous,
          [machineStatusKey(machine)]: {
            error: statusError,
            state: 'error',
            status: null,
          },
        }))
      }
      errors.push(
        cachedDevices
          ? 'Live MTConnect status is unavailable. Showing cached machine identity.'
          : `Live status unavailable: ${statusError}`,
      )
    }

    if (errors.length > 0) {
      setDetailState('error')
      setDetailError(errors.join(' / '))
    } else {
      setDetailState('ready')
    }
  }, [])

  const loadTools = useCallback(async (ip: string | null, machine: CachedMachine | null) => {
    const requestId = toolsRequestId.current + 1
    toolsRequestId.current = requestId

    if (!ip) {
      setTools(null)
      setToolsState('idle')
      setToolsError(null)
      return
    }

    setTools((previous) => (previous?.ip === ip ? previous : null))
    setToolsState('loading')
    setToolsError(null)

    try {
      const response = await fetchMachineTools(ip, machine?.devices[0]?.name, machine?.port)
      if (toolsRequestId.current !== requestId) return
      setTools(response)
      setToolsState('ready')
    } catch (err) {
      if (toolsRequestId.current !== requestId) return
      setToolsState('error')
      setToolsError(errorMessage(err))
    }
  }, [])

  const loadEvents = useCallback(async (ip: string | null, machine: CachedMachine | null) => {
    const requestId = eventsRequestId.current + 1
    eventsRequestId.current = requestId

    if (!ip) {
      setEvents(null)
      setEventsState('idle')
      setEventsError(null)
      return
    }

    setEvents((previous) => (previous?.ip === ip ? previous : null))
    setEventsState('loading')
    setEventsError(null)

    try {
      const response = await fetchMachineEvents(ip, machine?.devices[0]?.name, machine?.port)
      if (eventsRequestId.current !== requestId) return
      setEvents(response)
      setEventsState('ready')
    } catch (err) {
      if (eventsRequestId.current !== requestId) return
      setEventsState('error')
      setEventsError(errorMessage(err))
    }
  }, [])

  useEffect(() => {
    const onPopState = () => setRoute(parseAppRoute(window.location.pathname))
    window.addEventListener('popstate', onPopState)
    return () => window.removeEventListener('popstate', onPopState)
  }, [])

  useEffect(() => {
    let intervalId: number | undefined
    const timeoutId = window.setTimeout(() => {
      void loadMachines()
      intervalId = window.setInterval(() => void loadMachines(), MACHINE_REFRESH_MS)
    }, 0)

    return () => {
      window.clearTimeout(timeoutId)
      if (intervalId) window.clearInterval(intervalId)
    }
  }, [loadMachines])

  useEffect(() => {
    const timeoutId = window.setTimeout(() => void loadMachineStatuses(machines), 0)
    return () => window.clearTimeout(timeoutId)
  }, [loadMachineStatuses, machines])

  useEffect(() => {
    if (!canLoadDetail) return undefined

    let timeoutId: number | undefined
    let cancelled = false

    const poll = async () => {
      await loadDetail(selectedIp, selectedMachine)
      if (!cancelled && selectedIp) {
        timeoutId = window.setTimeout(() => void poll(), DETAIL_REFRESH_MS)
      }
    }

    void poll()

    return () => {
      cancelled = true
      if (timeoutId) window.clearTimeout(timeoutId)
    }
  }, [canLoadDetail, loadDetail, selectedIp, selectedMachine])

  useEffect(() => {
    if (route.page !== 'machine_tools' && route.page !== 'machine_tool') {
      return undefined
    }
    if (!canLoadDetail) return undefined

    let timeoutId: number | undefined
    let cancelled = false

    const poll = async () => {
      await loadTools(selectedIp, selectedMachine)
      if (!cancelled && selectedIp) {
        timeoutId = window.setTimeout(() => void poll(), DETAIL_REFRESH_MS)
      }
    }

    void poll()

    return () => {
      cancelled = true
      if (timeoutId) window.clearTimeout(timeoutId)
    }
  }, [canLoadDetail, loadTools, route.page, selectedIp, selectedMachine])

  useEffect(() => {
    if (route.page !== 'machine_events') {
      return undefined
    }
    if (!canLoadDetail) return undefined

    let timeoutId: number | undefined
    let cancelled = false

    const poll = async () => {
      await loadEvents(selectedIp, selectedMachine)
      if (!cancelled && selectedIp) {
        timeoutId = window.setTimeout(() => void poll(), DETAIL_REFRESH_MS)
      }
    }

    void poll()

    return () => {
      cancelled = true
      if (timeoutId) window.clearTimeout(timeoutId)
    }
  }, [canLoadDetail, loadEvents, route.page, selectedIp, selectedMachine])

  const detailPath = selectedIp ? machinePath(selectedIp) : '/'
  const toolsPath = selectedIp ? machineToolsPath(selectedIp) : '/'
  const eventsPath = selectedIp ? machineEventsPath(selectedIp) : '/'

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
          <Button
            className="justify-start"
            href="/"
            onClick={(event: MouseEvent<HTMLAnchorElement>) => navigate(event, '/')}
            variant="ghost"
          >
            <Server aria-hidden="true" className="size-4" />
            Machines
          </Button>
          {selectedIp ? (
            <>
              <Button
                className="justify-start"
                href={detailPath}
                onClick={(event: MouseEvent<HTMLAnchorElement>) => navigate(event, detailPath)}
                variant="ghost"
              >
                <Activity aria-hidden="true" className="size-4" />
                Status
              </Button>
              <Button
                className="justify-start"
                href={toolsPath}
                onClick={(event: MouseEvent<HTMLAnchorElement>) => navigate(event, toolsPath)}
                variant="ghost"
              >
                <Wrench aria-hidden="true" className="size-4" />
                Tools
              </Button>
              <Button
                className="justify-start"
                href={eventsPath}
                onClick={(event: MouseEvent<HTMLAnchorElement>) => navigate(event, eventsPath)}
                variant="ghost"
              >
                <History aria-hidden="true" className="size-4" />
                Events
              </Button>
              <Button
                className="justify-start"
                href={`${detailPath}#alarms`}
                onClick={(event: MouseEvent<HTMLAnchorElement>) => navigate(event, `${detailPath}#alarms`)}
                variant="ghost"
              >
                <AlertTriangle aria-hidden="true" className="size-4" />
                Alarms
              </Button>
            </>
          ) : null}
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
            <p className="text-xs font-semibold uppercase text-zinc-500 dark:text-zinc-400">
              Machine telemetry
            </p>
            <h1 className="mt-1 text-3xl font-semibold text-zinc-950 dark:text-zinc-50">Haas floor monitor</h1>
          </div>
        </header>

        {machinesError ? (
          <div className="mb-4 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800 dark:border-red-500/20 dark:bg-red-500/10 dark:text-red-200">
            {machinesError}
          </div>
        ) : null}

        {route.page === 'machine' ? (
          <MachineDetailPage
            detailError={detailError}
            detailState={detailState}
            devices={devices}
            ip={route.ip}
            machine={selectedMachine}
            onNavigate={navigate}
            status={status}
          />
        ) : route.page === 'machine_tools' ? (
          <MachineToolsPage
            ip={route.ip}
            machine={selectedMachine}
            onNavigate={navigate}
            tools={tools}
            toolsError={toolsError}
            toolsState={toolsState}
          />
        ) : route.page === 'machine_tool' ? (
          <MachineToolPage
            ip={route.ip}
            machine={selectedMachine}
            onNavigate={navigate}
            toolId={route.toolId}
            tools={tools}
            toolsError={toolsError}
            toolsState={toolsState}
          />
        ) : route.page === 'machine_events' ? (
          <MachineEventsPage
            events={events}
            eventsError={eventsError}
            eventsState={eventsState}
            ip={route.ip}
            machine={selectedMachine}
            onNavigate={navigate}
          />
        ) : (
          <MachinesPage
            discoveryError={discoveryError}
            discoveryReport={discoveryReport}
            discoveryState={discoveryState}
            machines={machines}
            machineStatuses={machineStatuses}
            machinesState={machinesState}
            onDiscoveryScan={rescanDiscovery}
            onNavigate={navigate}
          />
        )}
      </main>
    </div>
  )
}

function shouldHandleNavigation(event: MouseEvent<HTMLAnchorElement>) {
  const target = event.currentTarget.getAttribute('target')
  return (
    !event.defaultPrevented &&
    event.button === 0 &&
    !event.altKey &&
    !event.ctrlKey &&
    !event.metaKey &&
    !event.shiftKey &&
    (!target || target === '_self')
  )
}

function errorMessage(err: unknown) {
  return err instanceof Error ? err.message : String(err)
}
