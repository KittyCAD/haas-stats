export type AppRoute =
  | { page: 'machines' }
  | { page: 'machine'; ip: string }
  | { page: 'machine_tools'; ip: string }
  | { page: 'machine_tool'; ip: string; toolId: string }
  | { page: 'machine_events'; ip: string }

export function machinePath(ip: string) {
  return `/ui/machines/${encodeURIComponent(ip)}`
}

export function machineToolsPath(ip: string) {
  return `${machinePath(ip)}/tools`
}

export function machineToolPath(ip: string, toolId: string) {
  return `${machineToolsPath(ip)}/${encodeURIComponent(toolId)}`
}

export function machineEventsPath(ip: string) {
  return `${machinePath(ip)}/events`
}

export function parseAppRoute(pathname: string): AppRoute {
  const parts = pathname.split('/').filter(Boolean)
  if (parts.length === 5 && parts[0] === 'ui' && parts[1] === 'machines' && parts[3] === 'tools') {
    return { page: 'machine_tool', ip: decodePathSegment(parts[2]), toolId: decodePathSegment(parts[4]) }
  }
  if (parts.length === 4 && parts[0] === 'ui' && parts[1] === 'machines' && parts[3] === 'tools') {
    return { page: 'machine_tools', ip: decodePathSegment(parts[2]) }
  }
  if (parts.length === 4 && parts[0] === 'ui' && parts[1] === 'machines' && parts[3] === 'events') {
    return { page: 'machine_events', ip: decodePathSegment(parts[2]) }
  }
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
