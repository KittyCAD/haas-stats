export type AppRoute = { page: 'machines' } | { page: 'machine'; ip: string }

export function machinePath(ip: string) {
  return `/ui/machines/${encodeURIComponent(ip)}`
}

export function parseAppRoute(pathname: string): AppRoute {
  const parts = pathname.split('/').filter(Boolean)
  if (parts.length === 3 && parts[0] === 'ui' && parts[1] === 'machines') {
    return { page: 'machine', ip: decodePathSegment(parts[2]) }
  }

  return { page: 'machines' }
}

function decodePathSegment(segment: string) {
  try {
    return decodeURIComponent(segment)
  } catch {
    return segment
  }
}
