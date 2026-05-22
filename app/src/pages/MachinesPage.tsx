import type { MouseEvent } from 'react'
import { RefreshCw } from 'lucide-react'

import { Button } from '../components/Button'
import { LoadingState } from '../components/LoadingState'
import { MachineSummaryCards } from '../components/MachineSummaryCards'
import { MachinesTable } from '../components/MachinesTable'
import { Panel } from '../components/Panel'
import type { CachedMachine } from '../api/generated/CachedMachine'
import type { DiscoveryScanResponse } from '../api/generated/DiscoveryScanResponse'
import type { MachineStatusResponse } from '../api/generated/MachineStatusResponse'
import type { AsyncState } from '../lib/asyncState'
import { machinePath } from '../lib/routing'

export function MachinesPage({
  discoveryError,
  discoveryReport,
  discoveryState,
  machines,
  machinesState,
  onDiscoveryScan,
  onNavigate,
  selectedIp,
  selectedStatus,
}: {
  discoveryError: string | null
  discoveryReport: DiscoveryScanResponse | null
  discoveryState: AsyncState
  machines: CachedMachine[]
  machinesState: AsyncState
  onDiscoveryScan: () => void
  onNavigate: (event: MouseEvent<HTMLAnchorElement>, path: string) => void
  selectedIp: string | null
  selectedStatus: MachineStatusResponse | null
}) {
  return (
    <div className="space-y-4">
      <MachineSummaryCards machines={machines} selectedStatus={selectedStatus} />

      <Panel
        actions={
          <div className="flex items-center gap-2">
            {machinesState === 'loading' ? <LoadingState label="Refreshing" /> : null}
            <Button disabled={discoveryState === 'loading'} onClick={onDiscoveryScan} variant="secondary">
              <RefreshCw aria-hidden="true" className="size-4" />
              {discoveryState === 'loading' ? 'Scanning' : 'Rescan'}
            </Button>
          </div>
        }
        eyebrow="Discovery cache"
        title="Machines"
      >
        {discoveryError ? (
          <div className="mb-4 rounded-lg border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-800 dark:border-amber-500/20 dark:bg-amber-500/10 dark:text-amber-200">
            {discoveryError}
          </div>
        ) : null}
        {discoveryReport ? (
          <p className="mb-4 text-sm text-zinc-500 dark:text-zinc-400" aria-live="polite">
            Last scan found {discoveryReport.found.length} of {discoveryReport.scanned} addresses on{' '}
            {discoveryReport.network}.
          </p>
        ) : null}
        <div id="machines">
          <MachinesTable
            machines={machines}
            onOpenMachine={(event, machine) => onNavigate(event, machinePath(machine.ip))}
            selectedIp={selectedIp}
            selectedStatus={selectedStatus}
          />
        </div>
      </Panel>
    </div>
  )
}
