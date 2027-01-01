//! JSON as a source language, with JJPWRGEM as its language server (`jjp.toml`).

pulsar_plugins::installed!("pulsar-plugin.toml", build);

pub fn build(p: &mut pulsar_plugins::PluginBuilder) {
    pulsar_language::language_server_file!(p, "../jjp.toml", settings: "../jjp-settings.schema.json");
}

#[cfg(feature = "dll")]
plugin_editor_api::export_library_plugin!();

#[test]
fn json_files_have_a_language_server() {
    let registry = pulsar_language::LanguageRegistry::current();
    assert!(registry.server_for_path("a.json".as_ref()).is_some());
}
