import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import ts from 'typescript'

import {
  ignoredComponentFiles,
  interactiveComponentFiles,
  requiredSubcomponentsByStoryFile,
  trackedDirectories,
} from './storybook-coverage.config.js'

const appRoot = path.dirname(fileURLToPath(import.meta.url))
const ignoredFiles = new Set(ignoredComponentFiles)
const interactiveFiles = new Set(interactiveComponentFiles)

function toPosixPath(filePath) {
  return filePath.split(path.sep).join('/')
}

function walk(directoryPath) {
  const files = []

  for (const entry of fs.readdirSync(directoryPath, { withFileTypes: true })) {
    const entryPath = path.join(directoryPath, entry.name)

    if (entry.isDirectory()) {
      files.push(...walk(entryPath))
      continue
    }

    files.push(entryPath)
  }

  return files
}

function unwrapExpression(expression) {
  if (
    ts.isParenthesizedExpression(expression) ||
    ts.isAsExpression(expression) ||
    ts.isSatisfiesExpression(expression)
  ) {
    return unwrapExpression(expression.expression)
  }

  return expression
}

function getMetaObject(storyFile) {
  const sourceText = fs.readFileSync(path.join(appRoot, storyFile), 'utf8')
  const sourceFile = ts.createSourceFile(storyFile, sourceText, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX)
  let metaObject = null

  function visit(node) {
    if (!ts.isVariableDeclaration(node) || !ts.isIdentifier(node.name)) {
      ts.forEachChild(node, visit)
      return
    }

    if (node.name.text === 'meta' && node.initializer) {
      const initializer = unwrapExpression(node.initializer)
      if (ts.isObjectLiteralExpression(initializer)) {
        metaObject = initializer
      }
      return
    }

    if (!metaObject) {
      ts.forEachChild(node, visit)
    }
  }

  visit(sourceFile)
  return metaObject
}

function getMetaSubcomponents(storyFile) {
  const metaObject = getMetaObject(storyFile)
  const subcomponentsProperty = metaObject?.properties?.find(
    (property) =>
      ts.isPropertyAssignment(property) && ts.isIdentifier(property.name) && property.name.text === 'subcomponents',
  )

  if (!subcomponentsProperty || !ts.isPropertyAssignment(subcomponentsProperty)) {
    return new Set()
  }

  const initializer = unwrapExpression(subcomponentsProperty.initializer)
  if (!ts.isObjectLiteralExpression(initializer)) {
    return new Set()
  }

  const subcomponents = new Set()
  for (const property of initializer.properties) {
    if (ts.isShorthandPropertyAssignment(property) && ts.isIdentifier(property.name)) {
      subcomponents.add(property.name.text)
      continue
    }

    if (ts.isPropertyAssignment(property) && ts.isIdentifier(property.name)) {
      subcomponents.add(property.name.text)
    }
  }

  return subcomponents
}

function getExportedStories(storyFile) {
  const sourceText = fs.readFileSync(path.join(appRoot, storyFile), 'utf8')
  const sourceFile = ts.createSourceFile(storyFile, sourceText, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX)
  const stories = []

  for (const statement of sourceFile.statements) {
    if (!ts.isVariableStatement(statement)) continue
    const isExported = statement.modifiers?.some((modifier) => modifier.kind === ts.SyntaxKind.ExportKeyword)
    if (!isExported) continue

    for (const declaration of statement.declarationList.declarations) {
      if (!ts.isIdentifier(declaration.name) || !declaration.initializer) continue
      const initializer = unwrapExpression(declaration.initializer)
      if (!ts.isObjectLiteralExpression(initializer)) continue
      const hasPlay = initializer.properties.some(
        (property) =>
          ts.isPropertyAssignment(property) &&
          ((ts.isIdentifier(property.name) && property.name.text === 'play') ||
            (ts.isStringLiteral(property.name) && property.name.text === 'play')),
      )
      stories.push({ hasPlay, name: declaration.name.text })
    }
  }

  return stories
}

const componentFiles = trackedDirectories.flatMap((trackedDirectory) =>
  walk(path.join(appRoot, trackedDirectory))
    .filter((filePath) => filePath.endsWith('.tsx'))
    .filter((filePath) => !filePath.endsWith('.stories.tsx'))
    .map((filePath) => toPosixPath(path.relative(appRoot, filePath))),
)

const storyFiles = trackedDirectories.flatMap((trackedDirectory) =>
  walk(path.join(appRoot, trackedDirectory))
    .filter((filePath) => filePath.endsWith('.stories.tsx'))
    .map((filePath) => toPosixPath(path.relative(appRoot, filePath))),
)

const missingStories = []
const staleIgnoredFiles = []
const ignoredFilesWithStories = []
const orphanStories = []
const storiesWithManualTitles = []
const interactiveStoriesWithoutPlay = []
const staleInteractiveFiles = []
const storiesMissingRequiredSubcomponents = []

for (const componentFile of componentFiles) {
  const storyFile = componentFile.replace(/\.tsx$/u, '.stories.tsx')
  const hasStory = fs.existsSync(path.join(appRoot, storyFile))

  if (ignoredFiles.has(componentFile)) {
    if (hasStory) ignoredFilesWithStories.push(componentFile)
    continue
  }

  if (!hasStory) {
    missingStories.push({ componentFile, storyFile })
    continue
  }

  if (interactiveFiles.has(componentFile)) {
    const storyExports = getExportedStories(storyFile)
    if (!storyExports.some((story) => story.hasPlay)) {
      interactiveStoriesWithoutPlay.push({ componentFile, storyFile })
    }
  }
}

for (const ignoredFile of ignoredFiles) {
  if (!componentFiles.includes(ignoredFile)) {
    staleIgnoredFiles.push(ignoredFile)
  }
}

for (const interactiveFile of interactiveFiles) {
  if (!componentFiles.includes(interactiveFile)) {
    staleInteractiveFiles.push(interactiveFile)
  }
}

for (const storyFile of storyFiles) {
  const componentFile = storyFile.replace(/\.stories\.tsx$/u, '.tsx')

  if (!fs.existsSync(path.join(appRoot, componentFile))) {
    orphanStories.push(storyFile)
    continue
  }

  if (ignoredFiles.has(componentFile)) continue

  const metaObject = getMetaObject(storyFile)
  const titleProperty = metaObject?.properties?.find(
    (property) =>
      ts.isPropertyAssignment(property) && ts.isIdentifier(property.name) && property.name.text === 'title',
  )

  if (titleProperty) {
    storiesWithManualTitles.push(storyFile)
  }

  const requiredSubcomponents = requiredSubcomponentsByStoryFile[storyFile] ?? []
  if (requiredSubcomponents.length > 0) {
    const declaredSubcomponents = getMetaSubcomponents(storyFile)
    const missingSubcomponents = requiredSubcomponents.filter((subcomponent) => !declaredSubcomponents.has(subcomponent))

    if (missingSubcomponents.length > 0) {
      storiesMissingRequiredSubcomponents.push({ missingSubcomponents, storyFile })
    }
  }
}

if (
  missingStories.length > 0 ||
  staleIgnoredFiles.length > 0 ||
  staleInteractiveFiles.length > 0 ||
  ignoredFilesWithStories.length > 0 ||
  orphanStories.length > 0 ||
  storiesWithManualTitles.length > 0 ||
  interactiveStoriesWithoutPlay.length > 0 ||
  storiesMissingRequiredSubcomponents.length > 0
) {
  console.error('Storybook coverage check failed.\n')

  if (missingStories.length > 0) {
    console.error('Missing component stories:')
    for (const { componentFile, storyFile } of missingStories) console.error(`- ${componentFile} -> ${storyFile}`)
    console.error('')
  }

  if (staleIgnoredFiles.length > 0) {
    console.error('Stale ignored component entries:')
    for (const ignoredFile of staleIgnoredFiles) console.error(`- ${ignoredFile}`)
    console.error('')
  }

  if (staleInteractiveFiles.length > 0) {
    console.error('Stale interactive component entries:')
    for (const interactiveFile of staleInteractiveFiles) console.error(`- ${interactiveFile}`)
    console.error('')
  }

  if (ignoredFilesWithStories.length > 0) {
    console.error('Ignored components that already have stories:')
    for (const ignoredFile of ignoredFilesWithStories) console.error(`- ${ignoredFile}`)
    console.error('')
  }

  if (orphanStories.length > 0) {
    console.error('Stories without a matching component file:')
    for (const orphanStory of orphanStories) console.error(`- ${orphanStory}`)
    console.error('')
  }

  if (storiesWithManualTitles.length > 0) {
    console.error('Stories with manual titles:')
    for (const storyFile of storiesWithManualTitles) console.error(`- ${storyFile}`)
    console.error('')
  }

  if (interactiveStoriesWithoutPlay.length > 0) {
    console.error('Interactive components without a play test:')
    for (const { componentFile, storyFile } of interactiveStoriesWithoutPlay) {
      console.error(`- ${componentFile} -> ${storyFile}`)
    }
    console.error('')
  }

  if (storiesMissingRequiredSubcomponents.length > 0) {
    console.error('Stories missing required subcomponents:')
    for (const { missingSubcomponents, storyFile } of storiesMissingRequiredSubcomponents) {
      console.error(`- ${storyFile} -> ${missingSubcomponents.join(', ')}`)
    }
    console.error('')
  }

  console.error('Add sibling *.stories.tsx files for reusable components or explicitly exempt the component.')
  process.exit(1)
}

console.log(`Storybook coverage looks sane. Checked ${componentFiles.length} component files and ${storyFiles.length} story files.`)
