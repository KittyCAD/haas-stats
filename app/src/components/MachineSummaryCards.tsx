import { AlertTriangle, Binary, Clock3, Cpu, Gauge, Server } from 'lucide-react'

import { allAlarms, findField, formatSequenceRange, statusLabel, statusTone } from '../lib/status'
import type { CachedMachine } from '../api/generated/CachedMachine'
import type { MachineStatusResponse } from '../api/generated/MachineStatusResponse'
import { StatCard } from './StatCard'

export function MachineSummaryCards({
  machines,
  selectedStatus,
}: {
  machines: CachedMachine[]
  selectedStatus: MachineStatusResponse | null
}) {
  const deviceCount = machines.reduce((total, machine) => total + machine.devices.length, 0)
  const tone = statusTone(selectedStatus)
  const execution = selectedStatus ? findField(selectedStatus.status.devices, 'execution') : undefined
  const alarms = allAlarms(selectedStatus)

  return (
    <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-6">
      <StatCard icon={<Server className="size-4" />} label="Machines" meta="Cached discovery entries" value={machines.length} />
      <StatCard icon={<Cpu className="size-4" />} label="Devices" meta="Across known Haas controls" value={deviceCount} />
      <StatCard
        icon={<Gauge className="size-4" />}
        label="Execution"
        meta={execution?.label ?? 'Selected machine'}
        value={execution?.value ?? statusLabel(tone)}
      />
      <StatCard icon={<AlertTriangle className="size-4" />} label="Alarms" meta="Selected machine" value={alarms.length} />
      <StatCard icon={<Binary className="size-4" />} label="Sequence" meta="Selected machine" value={formatSequenceRange(selectedStatus)} />
      <StatCard icon={<Clock3 className="size-4" />} label="Version" meta="MTConnect agent" value={selectedStatus?.status.version ?? 'Unavailable'} />
    </div>
  )
}
