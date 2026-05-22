import type { ReactNode } from 'react'

import { cn } from '../lib/className'

export function StatCard({
  className,
  icon,
  label,
  meta,
  value,
}: {
  className?: string
  icon?: ReactNode
  label: string
  meta?: string
  value: ReactNode
}) {
  return (
    <div className={cn('rounded-lg border border-zinc-200/80 bg-white p-4 shadow-sm dark:border-zinc-800 dark:bg-zinc-950', className)}>
      <div className="flex items-center justify-between gap-3">
        <span className="text-sm font-medium text-zinc-500 dark:text-zinc-400">{label}</span>
        {icon ? <span className="text-zinc-400 dark:text-zinc-500">{icon}</span> : null}
      </div>
      <div className="mt-3 truncate text-2xl font-semibold tabular-nums text-zinc-950 dark:text-zinc-50">{value}</div>
      {meta ? <div className="mt-1 truncate text-xs text-zinc-500 dark:text-zinc-400">{meta}</div> : null}
    </div>
  )
}
