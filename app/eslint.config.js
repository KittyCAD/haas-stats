import js from '@eslint/js'
import { globalIgnores } from 'eslint/config'
import reactHooks from 'eslint-plugin-react-hooks'
import reactRefresh from 'eslint-plugin-react-refresh'
import storybook from 'eslint-plugin-storybook'
import globals from 'globals'
import tseslint from 'typescript-eslint'

import designSystem from './src/eslint/design-system-plugin.js'

const reactHooksConfig = reactHooks.configs['recommended-latest']
const reactRefreshConfig = reactRefresh.configs.vite

export default tseslint.config(
  globalIgnores(['dist', 'storybook-static', 'node_modules', 'src/api/generated']),
  {
    files: ['**/*.js'],
    extends: [js.configs.recommended],
    languageOptions: {
      ecmaVersion: 2023,
      globals: globals.node,
      sourceType: 'module',
    },
  },
  {
    files: ['**/*.{ts,tsx}'],
    extends: [js.configs.recommended, tseslint.configs.recommended],
    languageOptions: {
      ecmaVersion: 2023,
      globals: globals.browser,
    },
    plugins: {
      'design-system': designSystem,
      'react-hooks': reactHooks,
      ...(reactRefreshConfig.plugins ?? { 'react-refresh': reactRefresh }),
    },
    rules: {
      'design-system/no-data-testid': 'error',
      'design-system/no-hand-rolled-badges': 'error',
      'design-system/no-raw-buttons': 'error',
      'design-system/no-raw-styled-links': 'error',
      'design-system/no-raw-tables': 'error',
      ...(reactHooksConfig.rules ?? {}),
      ...(reactRefreshConfig.rules ?? {}),
      'react-refresh/only-export-components': [
        'error',
        {
          allowConstantExport: true,
        },
      ],
    },
  },
  storybook.configs['flat/recommended'],
)
