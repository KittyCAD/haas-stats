import { useEffect } from 'react'

import { Button } from './Button'
import { QrCode } from './QrCode'

export function ToolQrDialog({ onClose, value }: { onClose: () => void; value: string }) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onClose()
      }
    }

    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [onClose])

  return (
    <div
      aria-labelledby="tool-qr-title"
      aria-modal="true"
      className="fixed inset-0 z-50 flex items-center justify-center bg-zinc-950/70 p-4"
      onClick={onClose}
      role="dialog"
    >
      <div
        className="w-full max-w-sm rounded-lg border border-zinc-200 bg-white p-5 shadow-xl dark:border-zinc-800 dark:bg-zinc-950"
        onClick={(event) => event.stopPropagation()}
      >
        <div className="flex items-start justify-between gap-4">
          <div className="min-w-0">
            <p className="text-xs font-semibold uppercase tracking-wide text-zinc-500 dark:text-zinc-400">Tool QR</p>
            <h2 className="mt-1 font-mono text-2xl font-semibold text-zinc-950 dark:text-zinc-50" id="tool-qr-title">
              {value}
            </h2>
          </div>
          <Button onClick={onClose} variant="ghost">
            Close
          </Button>
        </div>
        <div className="mt-5 flex justify-center">
          <QrCode className="size-72 max-h-[70vh] max-w-full rounded-lg p-3" value={value} />
        </div>
      </div>
    </div>
  )
}
