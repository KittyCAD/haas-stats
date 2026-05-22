import type { Meta, StoryObj } from '@storybook/react-vite'

import { DataTable, type DataTableColumn } from './DataTable'

type Row = {
  endpoint: string
  machine: string
  status: string
}

const columns = [
  { id: 'machine', header: 'Machine', renderCell: (row) => row.machine },
  {
    id: 'endpoint',
    header: 'Endpoint',
    renderCell: (row) => <code className="rounded bg-zinc-100 px-1.5 py-0.5 text-xs dark:bg-zinc-900">{row.endpoint}</code>,
  },
  { id: 'status', header: 'Status', renderCell: (row) => row.status },
] satisfies DataTableColumn<Row>[]

const rows = [
  { endpoint: 'http://192.168.1.55:8082', machine: 'VF-3SSYT', status: 'Running' },
  { endpoint: 'http://192.168.1.72:8082', machine: 'UMC-500', status: 'Idle' },
] satisfies Row[]

const meta = {
  component: DataTable<Row>,
} satisfies Meta<typeof DataTable<Row>>

export default meta
type Story = StoryObj<typeof meta>

export const Basic = {
  args: {
    ariaLabel: 'Machines',
    columns,
    getRowKey: (row: Row) => row.machine,
    rows,
  },
} satisfies Story
