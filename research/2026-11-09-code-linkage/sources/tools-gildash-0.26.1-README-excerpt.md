<!-- Source: npm tarball @zipbul/gildash@0.26.1, package/README.md lines 42-46 and 260-270
     Retrieved: 2026-11-09
     Licence: MIT, Copyright (c) 2026 Junhyung Park
     Copied as data for research/2026-11-09-code-linkage/tools.md. Excerpt. -->

## 📋 Requirements

- **Bun** v1.3 or higher
- TypeScript source files: `.ts`, `.mts`, `.cts`

...
## ⚙️ Configuration

### `Gildash.open(options)`

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `projectRoot` | `string` | — | Absolute path to project root **(required)** |
| `extensions` | `string[]` | `['.ts', '.mts', '.cts']` | File extensions to index |
| `ignorePatterns` | `string[]` | `[]` | Glob patterns to exclude |
| `parseCacheCapacity` | `number` | `500` | LRU parse-cache capacity |
| `logger` | `Logger` | `console` | Custom logger (`{ error(...args): void }`) |
