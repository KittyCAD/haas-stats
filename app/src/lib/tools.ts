export function toolLabel(toolId: string) {
  const normalized = toolId.trim().toUpperCase()
  return normalized.startsWith('T') ? normalized : `T${normalized}`
}

export function normalizeToolId(value: string) {
  const normalized = value.trim().toUpperCase()
  return normalized.startsWith('T') ? normalized.slice(1) : normalized
}
