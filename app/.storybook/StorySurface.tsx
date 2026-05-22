import type { ReactNode } from 'react'

type PreviewTheme = 'Light' | 'Dark'

export function StorySurface({
  children,
  theme,
}: {
  children: ReactNode
  theme: PreviewTheme
}) {
  return (
    <div
      className="min-h-screen bg-zinc-100 p-6 text-zinc-950 dark:bg-zinc-950 dark:text-zinc-50"
      data-theme={theme}
    >
      <div className="mx-auto w-full max-w-6xl">{children}</div>
    </div>
  )
}
