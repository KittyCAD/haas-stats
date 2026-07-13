import type { MouseEvent } from 'react'
import { ArrowLeft, CircleDot, Wrench } from 'lucide-react'

import { Badge } from '../components/Badge'
import { Button } from '../components/Button'
import { DataTable, type DataTableColumn } from '../components/DataTable'
import { LoadingState } from '../components/LoadingState'
import { Panel } from '../components/Panel'
import type { CachedMachine } from '../api/generated/CachedMachine'
import type { DeviceToolInventory } from '../api/generated/DeviceToolInventory'
import type { MachineToolsResponse } from '../api/generated/MachineToolsResponse'
import type { ToolEntry } from '../api/generated/ToolEntry'
import type { ToolState } from '../api/generated/ToolState'
import type { AsyncState } from '../lib/asyncState'
import { machinePath } from '../lib/routing'
import { formatTimestamp, machineTitle } from '../lib/status'

type ToolColumnId = 'pocket' | 'tool' | 'type' | 'state' | 'updated'

const toolColumns: readonly DataTableColumn<ToolEntry, ToolColumnId>[] = [
  {
    id: 'pocket',
    header: 'Pocket',
    renderCell: (tool) => <span className="font-medium text-zinc-950 dark:text-zinc-50">{pocketLabel(tool)}</span>,
  },
  {
    id: 'tool',
    header: 'Tool',
    renderCell: (tool) => <span className="font-mono text-sm font-semibold">T{tool.tool_id}</span>,
  },
  {
    id: 'type',
    header: 'Type',
    renderCell: (tool) => tool.tool_type ?? <span className="text-zinc-500 dark:text-zinc-400">Not set</span>,
  },
  {
    id: 'state',
    header: 'State',
    renderCell: (tool) => <ToolStateBadge state={tool.state} />,
  },
  {
    id: 'updated',
    header: 'Updated',
    renderCell: (tool) => formatTimestamp(tool.timestamp),
  },
]

export function MachineToolsPage({
  ip,
  machine,
  onNavigate,
  tools,
  toolsError,
  toolsState,
}: {
  ip: string
  machine: CachedMachine | null
  onNavigate: (event: MouseEvent<HTMLAnchorElement>, path: string) => void
  tools: MachineToolsResponse | null
  toolsError: string | null
  toolsState: AsyncState
}) {
  const inventory = selectedInventory(tools)
  const title = machine ? machineTitle(machine) : ip
  const endpoint = tools?.endpoint ?? machine?.endpoint ?? `http://${ip}`

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-3">
        <Button href={machinePath(ip)} onClick={(event: MouseEvent<HTMLAnchorElement>) => onNavigate(event, machinePath(ip))} variant="ghost">
          <ArrowLeft aria-hidden="true" className="size-4" />
          Status
        </Button>
        {toolsState === 'loading' ? <LoadingState label="Polling tools" /> : null}
      </div>

      {toolsError ? (
        <div className="rounded-lg border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-800 dark:border-amber-500/20 dark:bg-amber-500/10 dark:text-amber-200">
          {toolsError}
        </div>
      ) : null}

      <Panel
        actions={inventory ? <Badge tone="info">{tableKindLabel(inventory.table_kind)}</Badge> : null}
        eyebrow={endpoint}
        title={`${title} tools`}
      >
        {inventory ? (
          <div className="space-y-5">
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
              <ToolMetric label="Stations" value={inventory.station_count ?? 'Unknown'} />
              <ToolMetric label="Pocketed" value={inventory.occupied_station_count} />
              <ToolMetric label="Current" value={inventory.active_tool_count} />
              <ToolMetric label="Raw slots" value={inventory.raw_slot_count} />
            </div>

            {inventory.notes.length > 0 ? (
              <div className="space-y-2 rounded-lg border border-amber-200 bg-amber-50 px-4 py-3 text-sm leading-6 text-amber-900 dark:border-amber-500/20 dark:bg-amber-500/10 dark:text-amber-100">
                {inventory.notes.map((note) => (
                  <p key={note}>{note}</p>
                ))}
              </div>
            ) : null}

            <DataTable
              ariaLabel={`${inventory.name} tool inventory`}
              columns={toolColumns}
              emptyContent={emptyToolsContent(inventory)}
              getRowKey={(tool) => `${tool.pocket ?? 'unknown'}:${tool.tool_id}:${tool.state}`}
              rows={inventory.tools}
            />
          </div>
        ) : toolsState === 'loading' ? (
          <LoadingState label="Loading tool table" />
        ) : (
          <div className="flex min-h-52 flex-col items-center justify-center gap-3 rounded-lg border border-dashed border-zinc-300 p-8 text-center text-zinc-500 dark:border-zinc-700 dark:text-zinc-400">
            <Wrench aria-hidden="true" className="size-6" />
            <p className="text-sm leading-6">No live tool table loaded for this machine yet.</p>
          </div>
        )}
      </Panel>
    </div>
  )
}

function selectedInventory(response: MachineToolsResponse | null): DeviceToolInventory | null {
  if (!response) return null
  return response.tools.devices.find((device) => device.name === response.device) ?? response.tools.devices[0] ?? null
}

function ToolMetric({ label, value }: { label: string; value: number | string }) {
  return (
    <div className="min-w-0 rounded-lg border border-zinc-200/80 bg-zinc-50 p-3 dark:border-zinc-800 dark:bg-zinc-900/60">
      <span className="block text-xs font-medium uppercase text-zinc-500 dark:text-zinc-400">{label}</span>
      <strong className="mt-1 block truncate text-sm tabular-nums text-zinc-950 dark:text-zinc-50">{value}</strong>
    </div>
  )
}

function ToolStateBadge({ state }: { state: ToolState }) {
  return (
    <Badge tone={toolStateTone(state)}>
      <CircleDot aria-hidden="true" className="size-3.5" />
      {toolStateLabel(state)}
    </Badge>
  )
}

function pocketLabel(tool: ToolEntry) {
  if (tool.state === 'active') return 'Current'
  if (tool.pocket && tool.pocket > 0) return `P${tool.pocket}`
  if (tool.state === 'unassigned') return 'Unassigned'
  return 'Unknown'
}

function toolStateTone(state: ToolState): 'neutral' | 'info' | 'success' | 'warning' | 'danger' {
  switch (state) {
    case 'active':
      return 'warning'
    case 'in_pocket':
      return 'success'
    case 'unassigned':
      return 'neutral'
    case 'unknown':
      return 'info'
  }
}

function toolStateLabel(state: ToolState) {
  switch (state) {
    case 'active':
      return 'Current'
    case 'in_pocket':
      return 'Pocketed'
    case 'unassigned':
      return 'Unassigned'
    case 'unknown':
      return 'Unknown'
  }
}

function tableKindLabel(kind: DeviceToolInventory['table_kind']) {
  switch (kind) {
    case 'lathe':
      return 'Lathe table'
    case 'mill':
      return 'Mill table'
    case 'unknown':
      return 'Unknown table'
  }
}

function emptyToolsContent(inventory: DeviceToolInventory) {
  if (inventory.notes.length > 0) return 'No usable loaded-tool rows are exposed by this machine.'
  return 'No tools are currently reported as loaded.'
}
