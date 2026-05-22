const RAW_BUTTON_FILE_SUFFIXES = ['/src/components/Button.tsx']
const RAW_TABLE_FILE_SUFFIXES = ['/src/components/DataTable.tsx']
const RAW_STYLED_LINK_FILE_SUFFIXES = ['/src/components/Button.tsx']
const BADGE_FILE_SUFFIXES = ['/src/components/Badge.tsx']

const RAW_TABLE_TAG_NAMES = new Set(['table', 'thead', 'tbody', 'tfoot', 'tr', 'th', 'td', 'caption', 'colgroup', 'col'])

const normalizePath = (filePath) => filePath.split('\\').join('/')

const isIgnoredFile = (filePath) =>
  /\.stories\./.test(filePath) || /\.(test|spec)\./.test(filePath) || filePath.includes('/tests/')

const hasAllowedSuffix = (filePath, suffixes) => suffixes.some((suffix) => filePath.endsWith(suffix))

const getContextFilePath = (context) => normalizePath(context.filename ?? context.getFilename?.() ?? '')

const getJsxName = (nameNode) => {
  if (nameNode.type === 'JSXIdentifier') return nameNode.name
  if (nameNode.type === 'JSXMemberExpression') return nameNode.property.name
  return null
}

const getAttribute = (node, attributeName) =>
  node.attributes.find(
    (attribute) =>
      attribute.type === 'JSXAttribute' &&
      attribute.name.type === 'JSXIdentifier' &&
      attribute.name.name === attributeName,
  ) ?? null

const collectStaticClassText = (node) => {
  if (!node) return ''

  switch (node.type) {
    case 'Literal':
      return typeof node.value === 'string' ? node.value : ''
    case 'JSXExpressionContainer':
      return collectStaticClassText(node.expression)
    case 'TemplateLiteral':
      return node.quasis.map((quasi) => quasi.value.cooked ?? '').join(' ')
    case 'ConditionalExpression':
      return [collectStaticClassText(node.consequent), collectStaticClassText(node.alternate)].join(' ')
    case 'LogicalExpression':
      return [collectStaticClassText(node.left), collectStaticClassText(node.right)].join(' ')
    case 'CallExpression':
      return node.arguments.map(collectStaticClassText).join(' ')
    case 'ArrayExpression':
      return node.elements.map(collectStaticClassText).join(' ')
    default:
      return ''
  }
}

const getClassTokens = (node) => {
  const attribute = getAttribute(node, 'className')
  if (!attribute?.value) return []

  const text = collectStaticClassText(attribute.value)
  if (!text.trim()) return []

  return Array.from(new Set(text.split(/\s+/).filter(Boolean)))
}

const isStyled = (node) => getClassTokens(node).length > 0

const hasBadgeShape = (tokens) =>
  tokens.includes('text-xs') &&
  (tokens.includes('rounded-md') || tokens.includes('rounded-full')) &&
  tokens.some((token) => token.startsWith('px-')) &&
  tokens.some((token) => token.startsWith('py-'))

const createNoRawButtonsRule = () => ({
  meta: {
    docs: { description: 'Disallow raw button tags outside the shared Button primitive.' },
    schema: [],
    type: 'problem',
  },
  create(context) {
    const filePath = getContextFilePath(context)
    if (isIgnoredFile(filePath) || hasAllowedSuffix(filePath, RAW_BUTTON_FILE_SUFFIXES)) return {}

    return {
      JSXOpeningElement(node) {
        if (getJsxName(node.name) === 'button') {
          context.report({ message: 'Use the shared Button component instead of a raw <button> element.', node })
        }
      },
    }
  },
})

const createNoRawTablesRule = () => ({
  meta: {
    docs: { description: 'Disallow raw table tags outside the shared DataTable primitive.' },
    schema: [],
    type: 'problem',
  },
  create(context) {
    const filePath = getContextFilePath(context)
    if (isIgnoredFile(filePath) || hasAllowedSuffix(filePath, RAW_TABLE_FILE_SUFFIXES)) return {}

    return {
      JSXOpeningElement(node) {
        const tagName = getJsxName(node.name)
        if (tagName && RAW_TABLE_TAG_NAMES.has(tagName)) {
          context.report({ message: 'Use the shared DataTable component instead of raw table markup.', node })
        }
      },
    }
  },
})

const createNoRawStyledLinksRule = () => ({
  meta: {
    docs: { description: 'Disallow styled anchor tags outside the shared Button primitive.' },
    schema: [],
    type: 'problem',
  },
  create(context) {
    const filePath = getContextFilePath(context)
    if (isIgnoredFile(filePath) || hasAllowedSuffix(filePath, RAW_STYLED_LINK_FILE_SUFFIXES)) return {}

    return {
      JSXOpeningElement(node) {
        if (getJsxName(node.name) === 'a' && isStyled(node)) {
          context.report({ message: 'Use the shared Button component for styled links.', node })
        }
      },
    }
  },
})

const createNoHandRolledBadgesRule = () => ({
  meta: {
    docs: { description: 'Disallow badge-shaped utility piles outside the shared Badge primitive.' },
    schema: [],
    type: 'problem',
  },
  create(context) {
    const filePath = getContextFilePath(context)
    if (isIgnoredFile(filePath) || hasAllowedSuffix(filePath, BADGE_FILE_SUFFIXES)) return {}

    return {
      JSXOpeningElement(node) {
        const tokens = getClassTokens(node)
        if (hasBadgeShape(tokens)) {
          context.report({ message: 'Use the shared Badge component instead of hand-rolled badge classes.', node })
        }
      },
    }
  },
})

const createNoDataTestIdRule = () => ({
  meta: {
    docs: { description: 'Prefer accessible queries over data-testid hooks.' },
    schema: [],
    type: 'problem',
  },
  create(context) {
    return {
      JSXOpeningElement(node) {
        if (getAttribute(node, 'data-testid')) {
          context.report({ message: 'Do not add data-testid. Assert accessible UI behavior instead.', node })
        }
      },
    }
  },
})

export default {
  rules: {
    'no-data-testid': createNoDataTestIdRule(),
    'no-hand-rolled-badges': createNoHandRolledBadgesRule(),
    'no-raw-buttons': createNoRawButtonsRule(),
    'no-raw-styled-links': createNoRawStyledLinksRule(),
    'no-raw-tables': createNoRawTablesRule(),
  },
}
