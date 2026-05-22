import type { StatusField } from '../api/generated/StatusField'
import { formatTimestamp } from '../lib/status'

export function StatusFieldGrid({
  emptyLabel = 'No fields reported',
  fields,
}: {
  emptyLabel?: string
  fields: StatusField[]
}) {
  if (fields.length === 0) {
    return <p className="text-sm leading-6 text-zinc-500 dark:text-zinc-400">{emptyLabel}</p>
  }

  return (
    <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
      {fields.map((field) => (
        <div
          className="min-w-0 rounded-lg border border-zinc-200/80 bg-zinc-50 p-3 dark:border-zinc-800 dark:bg-zinc-900/60"
          key={`${field.data_item_id}:${field.sequence}`}
        >
          <div className="truncate text-xs font-medium uppercase tracking-wide text-zinc-500 dark:text-zinc-400">
            {field.label}
          </div>
          <div className="mt-2 truncate text-lg font-semibold text-zinc-950 dark:text-zinc-50">{field.value}</div>
          <div className="mt-1 truncate text-xs text-zinc-500 dark:text-zinc-400">
            #{field.sequence.toLocaleString()} / {formatTimestamp(field.timestamp)}
          </div>
        </div>
      ))}
    </div>
  )
}
