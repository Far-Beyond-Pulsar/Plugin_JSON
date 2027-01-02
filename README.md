# JJPWRGEM

JJPWRGEM JSON Parser With Really Good Error Messages

An RFC 8259 compliant JSON language server and formatter!

```
$ echo -en "{\"coolKey\"}" | jjp check
error: expected colon after key, found `}`
 --> stdin:1:11
  |
1 | {"coolKey"}
  |  ---------^
  |  |
  |  expected due to `"coolKey"`
  |
help: insert colon and placeholder value
  |
1 | {"coolKey": "🐟🛹"}
  |           ++++++++

```

## Why JJP?

- Rich errors with context, descriptions, and patches
- [On large JSON files, diagnostics are up to ~5x faster and use ~20–25x less RAM than VSCode's LSP](https://github.com/20jasper/JJPWRGEM/blob/main/benches/lsp/lsp.md)
- Parses and pretty prints a 1.7MB file in ~7ms — [benchmarks](https://github.com/20jasper/JJPWRGEM/blob/main/benches/BENCHMARKS.md)

LSP providing

- diagnostics
- code actions
- formatting
- document symbols
- folding ranges
- selection ranges

Scales well for large files. There is no perceivable delay when editing a 68k line, 5MB file. Diagnostics, code actions, and formatting take around 20ms

## Installation

### Precompiled

```bash
mise use -g github:20jasper/jjpwrgem
```

Or `npm install -g jjpwrgem`, `cargo install jjpwrgem --locked`, or download a binary from [releases](https://github.com/20jasper/JJPWRGEM/releases)

## Settings

### `mode`

Output style

- `"pretty"` (default): Pretty print with indentation and line breaks
- `"uglify"`: Remove all insignificant whitespace, also known as minifying

### `preferredWidth`

Preferred maximum line width. Note this is not a hard maximum width

Default `80`.

Ignored when `mode` is `"uglify"`.

### `endOfLine`

Line ending to use when formatting output

- `"lf"` (default): Unix line endings (LF)
- `"crlf"`: Windows line endings (CRLF)
