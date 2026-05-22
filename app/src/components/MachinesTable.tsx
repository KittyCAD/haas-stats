import type { MouseEvent } from 'react'
import { ChevronRight, Cpu } from 'lucide-react'

import { machineSubtitle, machineTitle, statusTone } from '../lib/status'
import type { CachedMachine } from '../api/generated/CachedMachine'
import type { MachineStatusResponse } from '../api/generated/MachineStatusResponse'
import { machinePath } from '../lib/routing'
import { Button } from './Button'
import { DataTable, type DataTableColumn } from './DataTable'
import { MachineStatusBadge } from './MachineStatusBadge'

type MachineColumnId = 'machine' | 'endpoint' | 'agent' | 'devices' | 'status' | 'actions'

export function MachinesTable({
  machines,
  onOpenMachine,
  selectedIp,
  selectedStatus,
}: {
  machines: CachedMachine[]
  onOpenMachine: (event: MouseEvent<HTMLAnchorElement>, machine: CachedMachine) => void
  selectedIp: string | null
  selectedStatus: MachineStatusResponse | null
}) {
  if (machines.length === 0) {
    return (
      <div className="flex min-h-52 flex-col items-center justify-center gap-3 rounded-lg border border-dashed border-zinc-300 p-8 text-center text-zinc-500 dark:border-zinc-700 dark:text-zinc-400">
        <Cpu aria-hidden="true" className="size-7" />
        <h3 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">No machines discovered</h3>
        <p className="max-w-md text-sm leading-6">
          Auto discovery is running from the server. Check the discovery network or run the scan command if this shop
          network is different.
        </p>
      </div>
    )
  }

  const columns: readonly DataTableColumn<CachedMachine, MachineColumnId>[] = [
    {
      id: 'machine',
      header: 'Machine',
      renderCell: (machine) => (
        <Button
          className="h-auto items-start gap-0 px-0 py-0 text-left"
          href={machinePath(machine.ip)}
          onClick={(event: MouseEvent<HTMLAnchorElement>) => onOpenMachine(event, machine)}
          variant="link"
        >
          <span className="flex flex-col">
            <span className="font-semibold text-zinc-950 dark:text-zinc-50">{machineTitle(machine)}</span>
            <span className="mt-0.5 text-xs font-normal text-zinc-500 dark:text-zinc-400">
              {machineSubtitle(machine)}
            </span>
          </span>
        </Button>
      ),
    },
    {
      id: 'endpoint',
      header: 'Endpoint',
      renderCell: (machine) => (
        <code className="rounded bg-zinc-100 px-1.5 py-0.5 text-xs text-zinc-700 dark:bg-zinc-900 dark:text-zinc-300">
          {machine.endpoint}
        </code>
      ),
    },
    {
      id: 'agent',
      header: 'MTConnect',
      renderCell: (machine) => (
        <span className="flex flex-col">
          <span>{machine.sender || 'Unknown'}</span>
          <span className="text-xs text-zinc-500 dark:text-zinc-400">v{machine.version || 'unknown'}</span>
        </span>
      ),
    },
    {
      id: 'devices',
      header: 'Devices',
      renderCell: (machine) => machine.devices.length,
    },
    {
      id: 'status',
      header: 'Status',
      renderCell: (machine) => {
        const tone = machine.ip === selectedIp ? statusTone(selectedStatus) : 'unknown'
        return <MachineStatusBadge tone={tone} />
      },
    },
    {
      cellClassName: 'text-right',
      header: <span className="sr-only">Actions</span>,
      headerClassName: 'text-right',
      id: 'actions',
      renderCell: (machine) => (
        <Button
          aria-label={`Open ${machine.ip}`}
          href={machinePath(machine.ip)}
          onClick={(event: MouseEvent<HTMLAnchorElement>) => onOpenMachine(event, machine)}
          size="icon"
          variant="ghost"
        >
          <ChevronRight aria-hidden="true" className="size-4" />
        </Button>
      ),
    },
  ]

  return (
    <DataTable
      ariaLabel="Discovered Haas machines"
      columns={columns}
      getRowKey={(machine) => `${machine.ip}:${machine.port}`}
      rowClassName={(machine) => (machine.ip === selectedIp ? 'bg-zinc-950/[0.025] dark:bg-white/[0.04]' : undefined)}
      rows={machines}
    />
  )
}
