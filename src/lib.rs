//! JSON as a source language, with JJPWRGEM as its language server (`jjp.toml`).

use pulsar_language::Language;

pulsar_plugins::installed!("pulsar-plugin.toml", build);

pub fn build(p: &mut pulsar_plugins::PluginBuilder) {
    p.add(pulsar_plugins::PluginIcon {
        origin: p.origin(),
        format: pulsar_plugins::IconFormat::Png,
        bytes: include_bytes!("../icon.png"),
    });
    p.add(Language {
        origin: p.origin(),
        id: "json",
        display_name: "JSON",
        file_extensions: &["json", "jsonc"],
        language_ids: &[("jsonc", "jsonc")],
        highlight_id: "json",
        class_markers: &[],
        config_files: &[],
        compiler: None,
        server: Some(Box::leak(Box::new(
            pulsar_language::server_file!("../jjp.toml").spec,
        ))),
    });
}

#[cfg(feature = "dll")]
plugin_editor_api::export_library_plugin!();

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn json_files_are_served_by_jjpwrgem() {
        let registry = pulsar_language::LanguageRegistry::current();
        for name in ["/p/a.json", "/p/a.jsonc"] {
            let server = registry.server_for_path(Path::new(name));
            assert_eq!(server.map(|(_, spec)| spec.id), Some("jjpwrgem"), "{name}");
        }
    }
}
