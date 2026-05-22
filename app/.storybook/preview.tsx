import type { Preview } from '@storybook/react-vite'

import '../src/styles.css'
import { StorySurface } from './StorySurface'

const previewThemes = ['Light', 'Dark'] as const
type PreviewTheme = (typeof previewThemes)[number]

function resolvePreviewTheme(value: unknown): PreviewTheme {
  return value === 'Dark' ? 'Dark' : 'Light'
}

const preview = {
  globalTypes: {
    theme: {
      description: 'Dashboard theme',
      toolbar: {
        title: 'Theme',
        icon: 'mirror',
        items: [...previewThemes],
        dynamicTitle: true,
      },
    },
  },
  initialGlobals: {
    theme: 'Light',
  },
  parameters: {
    a11y: {
      test: 'error',
    },
    controls: {
      matchers: {
        color: /(background|color)$/i,
        date: /Date$/i,
      },
    },
    docs: {
      toc: true,
    },
    layout: 'fullscreen',
  },
  decorators: [
    (Story, context) => (
      <StorySurface theme={resolvePreviewTheme(context.globals.theme)}>
        <Story />
      </StorySurface>
    ),
  ],
} satisfies Preview

export default preview
