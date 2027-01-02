# JSON by JJPWRGEM

Edit `.json` and `.jsonc` files in the Pulsar editor with help from a language server. The plugin connects the editor to [JJPWRGEM](https://github.com/20jasper/JJPWRGEM#readme), which gives readable error messages, an outline of the file and formatting.

![expected colon after key](error.png)

![insert the missing colon](fix.png)

## Get started

1. [Install `jjp`](https://github.com/20jasper/JJPWRGEM/blob/main/readme.md#installation), the program that JJPWRGEM provides.
2. Open a `.json` or `.jsonc` file in your project.

The plugin comes with Pulsar and is on by default, so there is nothing to add to your project. To turn it off for a project, add this to the project's `Pulsar.toml`:

```toml
[plugins]
"pulsar.json" = false
```

The [settings of the language server](https://github.com/20jasper/JJPWRGEM/blob/main/crates/lsp/readme.md#settings) choose how it formats: pretty or minified, the preferred line width and the line ending.

## What you need

- The Pulsar editor. The plugin is a tool for the editor only, so games do not include it.
- `jjp` on your `PATH` or in the `bin` folder of Cargo. If it is somewhere else, set its path in the settings.

## For developers

The crate is `json_plugin`. It registers the languages JSON and JSONC and their language server, and holds no code of its own beyond that.

| File | What it holds |
|---|---|
| `pulsar-plugin.toml` | The plugin's id (`pulsar.json`), name and defaults |
| `jjp.toml` | The language server and the file types it serves |
| `jjp-settings.schema.json` | The settings the server accepts |
| `src/lib.rs` | The registrations and a test |

The repository has no workspace of its own. Build and test it inside a [Pulsar-Native](https://github.com/Far-Beyond-Pulsar/Pulsar-Native) checkout, where it is the submodule `plugins/vendor/json`:

```bash
cargo test -p json_plugin
cargo build -p json_plugin --release --features dll
```

The plugin is licensed under the [Mozilla Public License 2.0](LICENSE). JJPWRGEM has its own [MIT license](LICENSE-JJPWRGEM).
