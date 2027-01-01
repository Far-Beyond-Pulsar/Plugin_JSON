//! JSON as a source language, with JJPWRGEM as its language server (`jjp.toml`).

pulsar_plugins::installed!("pulsar-plugin.toml", build);

pub fn build(p: &mut pulsar_plugins::PluginBuilder) {
    pulsar_language::language_server_file!(p, "../jjp.toml", settings: "../jjp-settings.schema.json");
}

#[cfg(feature = "dll")]
plugin_editor_api::export_library_plugin!();

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn json_and_jsonc_files_are_served_by_jjpwrgem() {
        let registry = pulsar_language::LanguageRegistry::current();
        for (name, id) in [("/p/a.json", "json"), ("/p/a.jsonc", "jsonc")] {
            let (language, spec) = registry.server_for_path(Path::new(name)).expect(name);
            assert_eq!((language.id, spec.id), (id, "jjpwrgem"));
        }
    }
}
