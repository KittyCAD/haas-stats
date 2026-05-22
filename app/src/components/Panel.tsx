import type { ReactNode } from 'react'

import { cn } from '../lib/className'

export function Panel({
  actions,
  children,
  className,
  eyebrow,
  title,
}: {
  actions?: ReactNode
  children: ReactNode
  className?: string
  eyebrow?: string
  title: string
}) {
  return (
    <section
      className={cn(
        'overflow-hidden rounded-lg border border-zinc-200/80 bg-white shadow-sm dark:border-zinc-800 dark:bg-zinc-950',
        className,
      )}
    >
      <div className="flex items-start justify-between gap-4 border-b border-zinc-200/80 px-4 py-3 dark:border-zinc-800">
        <div className="min-w-0">
          {eyebrow ? (
            <p className="truncate text-xs font-semibold uppercase tracking-wide text-zinc-500 dark:text-zinc-400">
              {eyebrow}
            </p>
          ) : null}
          <h2 className="text-base font-semibold text-zinc-950 dark:text-zinc-50">{title}</h2>
        </div>
        {actions ? <div className="flex shrink-0 items-center gap-2">{actions}</div> : null}
      </div>
      <div className="p-4">{children}</div>
    </section>
  )
}
