import type { AnchorHTMLAttributes, ButtonHTMLAttributes, ReactNode } from 'react'

import { cn } from '../lib/className'

export type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'danger' | 'link'
export type ButtonSize = 'sm' | 'md' | 'icon'

type CommonProps = {
  children: ReactNode
  className?: string
  size?: ButtonSize
  variant?: ButtonVariant
}

type ButtonProps = CommonProps & Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'className'>
type AnchorProps = CommonProps & { href: string } & Omit<AnchorHTMLAttributes<HTMLAnchorElement>, 'className'>

export type SharedButtonProps = ButtonProps | AnchorProps

const baseClassName =
  'inline-flex select-none items-center justify-center gap-2 whitespace-nowrap text-sm font-semibold no-underline transition-colors duration-150 ease-out focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500/40 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-60'

const sizeClassNames: Record<ButtonSize, string> = {
  sm: 'h-8 px-3',
  md: 'h-9 px-3.5',
  icon: 'size-8 p-0',
}

const variantClassNames: Record<ButtonVariant, string> = {
  primary:
    'rounded-md border border-transparent bg-zinc-950 text-white shadow-sm hover:bg-zinc-800 dark:bg-zinc-50 dark:text-zinc-950 dark:hover:bg-zinc-200',
  secondary:
    'rounded-md border border-zinc-300 bg-white text-zinc-900 shadow-sm hover:bg-zinc-50 dark:border-zinc-700 dark:bg-zinc-900 dark:text-zinc-100 dark:hover:bg-zinc-800',
  ghost:
    'rounded-md border border-transparent bg-transparent text-zinc-700 shadow-none hover:bg-zinc-100 hover:text-zinc-950 dark:text-zinc-300 dark:hover:bg-zinc-900 dark:hover:text-zinc-50',
  danger:
    'rounded-md border border-transparent bg-red-600 text-white shadow-sm hover:bg-red-500 dark:bg-red-500 dark:hover:bg-red-400',
  link: 'h-auto border-b-2 border-b-transparent bg-transparent px-0 py-0 text-zinc-600 transition-[border-color,color] hover:border-b-zinc-400 hover:text-zinc-950 dark:text-zinc-300 dark:hover:border-b-zinc-500 dark:hover:text-zinc-50',
}

function buttonClassName({
  className,
  size = 'sm',
  variant = 'secondary',
}: {
  className?: string
  size?: ButtonSize
  variant?: ButtonVariant
}) {
  return cn(
    baseClassName,
    variant === 'link' ? null : sizeClassNames[size],
    variantClassNames[variant],
    className,
  )
}

export function Button(props: SharedButtonProps) {
  if ('href' in props) {
    const { children, className, size = 'sm', variant = 'secondary', ...anchorProps } = props

    return (
      <a className={buttonClassName({ className, size, variant })} {...anchorProps}>
        {children}
      </a>
    )
  }

  const { children, className, size = 'sm', type = 'button', variant = 'secondary', ...buttonProps } = props

  return (
    <button className={buttonClassName({ className, size, variant })} type={type} {...buttonProps}>
      {children}
    </button>
  )
}
