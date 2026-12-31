# JSON by JJPWRGEM

JSON and JSONC support for the [Pulsar](https://github.com/Far-Beyond-Pulsar/Pulsar-Native) editor, powered by
[JJPWRGEM](https://github.com/20jasper/JJPWRGEM), the JSON parser with really good error messages.

- Errors while you type
- An outline of the file (Go to Symbol)
- Formatting

## Use it

1. Install `jjp`, for example with `mise use -g github:20jasper/jjpwrgem`, `npm install -g jjpwrgem` or
   `cargo install jjpwrgem --locked`.
2. Turn on **JSON by JJPWRGEM** for your project.

Pulsar looks for `jjp` on `PATH`. You can also set its path in the language server settings.

## How it works

`jjp.toml` describes the language server, and `src/lib.rs` registers the language. Pulsar-Native vendors this repository
at `plugins/vendor/json`, and it builds only there:

```
cargo test -p json_plugin
```

The plugin is licensed under MPL-2.0. The icon is the JJPWRGEM axolotl, under JJPWRGEM's MIT license
(`LICENSE-JJPWRGEM`).
