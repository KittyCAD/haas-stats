import { useState, type MouseEvent } from 'react'
import { ArrowLeft, CircleDot, Wrench } from 'lucide-react'

import { Badge } from '../components/Badge'
import { Button } from '../components/Button'
import { DataTable, type DataTableColumn } from '../components/DataTable'
import { LoadingState } from '../components/LoadingState'
import { Panel } from '../components/Panel'
import { QrCode } from '../components/QrCode'
import { ToolQrDialog } from '../components/ToolQrDialog'
import type { CachedMachine } from '../api/generated/CachedMachine'
import type { DeviceToolInventory } from '../api/generated/DeviceToolInventory'
import type { MachineToolsResponse } from '../api/generated/MachineToolsResponse'
import type { ToolDetailField } from '../api/generated/ToolDetailField'
import type { ToolEntry } from '../api/generated/ToolEntry'
import type { ToolState } from '../api/generated/ToolState'
import type { AsyncState } from '../lib/asyncState'
import { machineToolsPath } from '../lib/routing'
import { formatTimestamp, machineTitle } from '../lib/status'
import { normalizeToolId, toolLabel } from '../lib/tools'

type ToolDetailColumnId = 'field' | 'value' | 'source' | 'updated'

const detailColumns: readonly DataTableColumn<ToolDetailField, ToolDetailColumnId>[] = [
  {
    id: 'field',
    header: 'Field',
    renderCell: (field) => <span className="font-medium text-zinc-950 dark:text-zinc-50">{field.label}</span>,
  },
  {
    id: 'value',
    header: 'Value',
    renderCell: (field) => <span className="font-mono text-sm">{field.value}</span>,
  },
  {
    id: 'source',
    header: 'Source',
    renderCell: (field) => <span className="font-mono text-xs text-zinc-500 dark:text-zinc-400">{field.data_item_id}</span>,
  },
  {
    id: 'updated',
    header: 'Updated',
    renderCell: (field) => formatTimestamp(field.timestamp),
  },
]

export function MachineToolPage({
  ip,
  machine,
  onNavigate,
  toolId,
  tools,
  toolsError,
  toolsState,
}: {
  ip: string
  machine: CachedMachine | null
  onNavigate: (event: MouseEvent<HTMLAnchorElement>, path: string) => void
  toolId: string
  tools: MachineToolsResponse | null
  toolsError: string | null
  toolsState: AsyncState
}) {
  const inventory = selectedInventory(tools)
  const tool = selectedTool(inventory, toolId)
  const [expandedQr, setExpandedQr] = useState<string | null>(null)
  const title = machine ? machineTitle(machine) : ip
  const endpoint = tools?.endpoint ?? machine?.endpoint ?? `http://${ip}`
  const label = tool ? toolLabel(tool.tool_id) : toolLabel(toolId)
  const toolsPath = machineToolsPath(ip)

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-3">
        <Button href={toolsPath} onClick={(event: MouseEvent<HTMLAnchorElement>) => onNavigate(event, toolsPath)} variant="ghost">
          <ArrowLeft aria-hidden="true" className="size-4" />
          Tools
        </Button>
        {toolsState === 'loading' ? <LoadingState label="Polling tool" /> : null}
      </div>

      {toolsError ? (
        <div className="rounded-lg border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-800 dark:border-amber-500/20 dark:bg-amber-500/10 dark:text-amber-200">
          {toolsError}
        </div>
      ) : null}

      <Panel
        actions={tool ? <ToolStateBadge state={tool.state} /> : null}
        eyebrow={endpoint}
        title={`${title} ${label}`}
      >
        {tool ? (
          <div className="space-y-5">
            <div className="grid gap-4 lg:grid-cols-[auto_minmax(0,1fr)]">
              <div className="flex justify-center lg:justify-start">
                <Button
                  aria-label={`Open large QR code for ${label}`}
                  className="size-60 rounded-lg p-2 hover:bg-zinc-100 dark:hover:bg-zinc-900"
                  onClick={() => setExpandedQr(label)}
                  size="icon"
                  variant="ghost"
                >
                  <QrCode className="size-56 rounded-lg p-3" value={label} />
                </Button>
              </div>
              <div className="grid content-start gap-3 sm:grid-cols-2">
                <ToolMetric label="Tool" value={label} />
                <ToolMetric label="Pocket" value={pocketLabel(tool)} />
                <ToolMetric label="State" value={toolStateLabel(tool.state)} />
                <ToolMetric label="Type" value={tool.tool_type ?? 'Not set'} />
              </div>
            </div>

            <DataTable
              ariaLabel={`${label} detail fields`}
              columns={detailColumns}
              emptyContent="No additional tool fields are reported for this tool."
              getRowKey={(field) => `${field.data_item_id}:${field.sequence}:${field.value}`}
              rows={tool.details}
            />
          </div>
        ) : toolsState === 'loading' ? (
          <LoadingState label="Loading tool details" />
        ) : (
          <div className="flex min-h-52 flex-col items-center justify-center gap-3 rounded-lg border border-dashed border-zinc-300 p-8 text-center text-zinc-500 dark:border-zinc-700 dark:text-zinc-400">
            <Wrench aria-hidden="true" className="size-6" />
            <p className="text-sm leading-6">No live data is available for {label}.</p>
          </div>
        )}
      </Panel>

      {expandedQr ? <ToolQrDialog onClose={() => setExpandedQr(null)} value={expandedQr} /> : null}
    </div>
  )
}

function selectedInventory(response: MachineToolsResponse | null): DeviceToolInventory | null {
  if (!response) return null
  return response.tools.devices.find((device) => device.name === response.device) ?? response.tools.devices[0] ?? null
}

function selectedTool(inventory: DeviceToolInventory | null, toolId: string): ToolEntry | null {
  if (!inventory) return null
  const needle = normalizeToolId(toolId)
  return inventory.tools.find((tool) => normalizeToolId(tool.tool_id) === needle) ?? null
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
