import type { Key, ReactNode } from 'react'

import { cn } from '../lib/className'

export type DataTableColumn<Row, ColumnId extends string = string> = {
  id: ColumnId
  header: ReactNode
  renderCell: (row: Row, rowIndex: number) => ReactNode
  cellClassName?: string | ((row: Row, rowIndex: number) => string | undefined)
  headerClassName?: string
}

export type DataTableProps<Row, ColumnId extends string = string> = {
  ariaLabel: string
  columns: readonly DataTableColumn<Row, ColumnId>[]
  emptyContent?: ReactNode
  getRowKey: (row: Row, rowIndex: number) => Key
  rowClassName?: string | ((row: Row, rowIndex: number) => string | undefined)
  rows: readonly Row[]
}

const resolveClassName = <Row,>(
  value: string | ((row: Row, rowIndex: number) => string | undefined) | undefined,
  row: Row,
  rowIndex: number,
) => (typeof value === 'function' ? value(row, rowIndex) : value)

export function DataTable<Row, ColumnId extends string = string>({
  ariaLabel,
  columns,
  emptyContent = 'No results found.',
  getRowKey,
  rowClassName,
  rows,
}: DataTableProps<Row, ColumnId>) {
  const emptyColSpan = Math.max(columns.length, 1)

  return (
    <div className="overflow-x-auto">
      <table aria-label={ariaLabel} className="min-w-full border-collapse text-sm">
        <thead className="border-b border-zinc-200/80 text-left dark:border-white/10">
          <tr>
            {columns.map((column) => (
              <th
                className={cn(
                  'px-4 py-3 text-left text-sm font-semibold text-zinc-900 dark:text-zinc-100',
                  column.headerClassName,
                )}
                key={column.id}
                scope="col"
              >
                {column.header}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-zinc-200/80 dark:divide-white/10">
          {rows.length === 0 ? (
            <tr>
              <td
                className="px-4 py-10 text-center text-sm leading-6 text-zinc-500 dark:text-zinc-400"
                colSpan={emptyColSpan}
              >
                {emptyContent}
              </td>
            </tr>
          ) : (
            rows.map((row, rowIndex) => (
              <tr
                className={cn(
                  'transition hover:bg-zinc-950/[0.025] dark:hover:bg-white/[0.03]',
                  resolveClassName(rowClassName, row, rowIndex),
                )}
                key={getRowKey(row, rowIndex)}
              >
                {columns.map((column) => (
                  <td
                    className={cn(
                      'px-4 py-3.5 align-top text-sm leading-6 text-zinc-700 dark:text-zinc-200',
                      resolveClassName(column.cellClassName, row, rowIndex),
                    )}
                    key={column.id}
                  >
                    {column.renderCell(row, rowIndex)}
                  </td>
                ))}
              </tr>
            ))
          )}
        </tbody>
      </table>
    </div>
  )
}
