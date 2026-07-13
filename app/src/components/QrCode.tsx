import { QRCodeSVG } from 'qrcode.react'

import { cn } from '../lib/className'

export function QrCode({
  className,
  value,
}: {
  className?: string
  value: string
}) {
  return (
    <QRCodeSVG
      bgColor="#ffffff"
      className={cn(
        'size-14 shrink-0 rounded-md border border-zinc-200 bg-white p-1 text-zinc-950 shadow-sm dark:border-zinc-700',
        className,
      )}
      fgColor="#09090b"
      level="H"
      marginSize={4}
      minVersion={1}
      role="img"
      size={256}
      title={`QR code for ${value}`}
      value={value}
    />
  )
}
