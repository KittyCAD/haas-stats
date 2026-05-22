import type { StorybookConfig } from '@storybook/react-vite'

const config: StorybookConfig = {
  stories: [
    '../src/design-system/**/*.mdx',
    {
      directory: '../src/components',
      files: '**/*.stories.@(ts|tsx)',
      titlePrefix: 'Design System',
    },
  ],
  addons: ['@storybook/addon-a11y', '@storybook/addon-docs'],
  docs: {
    defaultName: 'Reference',
  },
  framework: '@storybook/react-vite',
}

export default config
