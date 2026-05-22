import { readdir, readFile } from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

import postcss from 'postcss'

const __filename = fileURLToPath(import.meta.url)
const __dirname = path.dirname(__filename)
const stylesRoot = path.join(__dirname, 'src')

function hasLayerAncestor(node) {
  let current = node.parent

  while (current) {
    if (current.type === 'atrule' && current.name === 'layer') {
      return true
    }

    current = current.parent
  }

  return false
}

function isWithinAllowedAtRule(node) {
  let current = node.parent

  while (current) {
    if (current.type === 'atrule' && ['keyframes', '-webkit-keyframes'].includes(current.name)) {
      return true
    }

    current = current.parent
  }

  return false
}

export function findUnlayeredCssRules(source, from = '<inline>') {
  const root = postcss.parse(source, { from })
  const problems = []

  root.walkRules((rule) => {
    if (hasLayerAncestor(rule) || isWithinAllowedAtRule(rule)) {
      return
    }

    const start = rule.source?.start
    problems.push({
      column: start?.column ?? 1,
      line: start?.line ?? 1,
      selector: rule.selector,
    })
  })

  return problems
}

async function collectCssFiles(dir) {
  const entries = await readdir(dir, { withFileTypes: true })
  const files = await Promise.all(
    entries.map(async (entry) => {
      const fullPath = path.join(dir, entry.name)
      if (entry.isDirectory()) return collectCssFiles(fullPath)
      if (entry.isFile() && entry.name.endsWith('.css')) return [fullPath]
      return []
    }),
  )

  return files.flat()
}

async function main() {
  const cssFiles = await collectCssFiles(stylesRoot)
  const failures = []

  for (const filePath of cssFiles) {
    const source = await readFile(filePath, 'utf8')
    const problems = findUnlayeredCssRules(source, filePath)

    for (const problem of problems) {
      failures.push(
        `${path.relative(__dirname, filePath)}:${problem.line}:${problem.column} selector "${problem.selector}" must live inside a Tailwind @layer block`,
      )
    }
  }

  if (failures.length === 0) return

  console.error('Unlayered CSS rules found:\n')
  for (const failure of failures) console.error(`- ${failure}`)
  process.exitCode = 1
}

if (process.argv[1] && path.resolve(process.argv[1]) === __filename) {
  await main()
}
