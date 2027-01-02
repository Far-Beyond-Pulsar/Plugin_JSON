//! JSON as a source language, with JJPWRGEM as its language server (`jjp.toml`).

pulsar_plugins::installed!("pulsar-plugin.toml", build);

pub fn build(p: &mut pulsar_plugins::PluginBuilder) {
    pulsar_language::language_server_file!(p, "../jjp.toml", settings: "../jjp-settings.schema.json");
    pulsar_language::grammar_files!(
        p,
        "../jjp.toml",
        [
            "../grammars/JSON.tmLanguage.json",
            "../grammars/JSONC.tmLanguage.json",
            "../grammars/json-language-configuration.json",
            "../grammars/jsonc-language-configuration.json",
        ]
    );
}

#[cfg(feature = "dll")]
plugin_editor_api::export_library_plugin!();

#[test]
fn json_files_have_a_language_server() {
    let registry = pulsar_language::LanguageRegistry::current();
    assert!(registry.server_for_path("a.json".as_ref()).is_some());
}

#[test]
fn the_grammars_color_keys_and_comments() {
    use mockaco_language::SyntaxHighlightProvider as _;

    let registry = pulsar_language::LanguageRegistry::current();
    let grammars = mockaco_language::TextMateGrammars::new().unwrap();
    for (id, text) in [("json", "{\n\"a\": 1\n}"), ("jsonc", "{\n\"a\": 1 // b\n}")] {
        grammars
            .add(id, registry.grammar(id).unwrap().source)
            .unwrap();
        let snapshot = mockaco_core::Document::new(text).snapshot();
        let result = grammars
            .provider(id)
            .unwrap()
            .highlight(&snapshot, 0..text.len())
            .unwrap();
        let has = |kind| {
            result
                .tokens
                .iter()
                .any(|token| token.kind.as_str() == kind)
        };
        assert!(has("property") && has("number"), "{id}: {result:?}");
        assert_eq!(has("comment"), id == "jsonc");
    }
}
