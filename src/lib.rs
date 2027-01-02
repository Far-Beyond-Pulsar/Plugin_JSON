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

#[cfg(test)]
mod tests {
    use mockaco_core::Document;
    use mockaco_language::{SyntaxHighlightProvider as _, TextMateGrammars};

    fn kinds(grammar: &str, text: &str) -> Vec<(String, String)> {
        let registry = pulsar_language::LanguageRegistry::current();
        let registered = registry
            .grammar(grammar)
            .unwrap_or_else(|| panic!("the {grammar} grammar is registered"));
        let grammars = TextMateGrammars::new().expect("the grammar set starts");
        grammars
            .add(grammar, registered.source)
            .unwrap_or_else(|error| panic!("{grammar} loads: {error}"));
        let provider = grammars
            .provider(grammar)
            .unwrap_or_else(|error| panic!("{grammar} makes a provider: {error}"));
        let document = Document::new(text);
        let snapshot = document.snapshot();
        let result = provider
            .highlight(&snapshot, 0..snapshot.len_bytes())
            .expect("the document highlights");
        result
            .tokens
            .into_iter()
            .map(|token| (text[token.range].to_owned(), token.kind.as_str().to_owned()))
            .collect()
    }

    #[test]
    fn both_grammars_are_registered() {
        let registry = pulsar_language::LanguageRegistry::current();
        for (id, scope) in [("json", "source.json"), ("jsonc", "source.json.comments")] {
            let grammar = registry
                .grammar(id)
                .unwrap_or_else(|| panic!("the {id} grammar is registered"));
            assert!(grammar.source.contains(scope), "{id} has {scope} grammar");
            let configuration = grammar.configuration.expect("a configuration");
            if id == "json" {
                assert!(
                    !configuration.contains("comments"),
                    "plain JSON has no comment markers"
                );
            } else {
                assert!(
                    configuration.contains("lineComment") && configuration.contains("blockComment"),
                    "JSONC has comment markers"
                );
            }
        }
    }

    #[test]
    fn the_json_grammar_colours_values() {
        let tokens = kinds("json", r#"{"key": "value", "n": 12, "yes": true}"#);
        let kind = |text: &str| {
            tokens
                .iter()
                .find(|(found, _)| found == text)
                .map(|(_, kind)| kind.as_str())
                .unwrap_or_else(|| panic!("{text} has a token"))
        };
        assert_eq!(kind("\"key\""), "property");
        assert_eq!(kind("\"value\""), "string");
        assert_eq!(kind("12"), "number");
        assert_eq!(kind("true"), "constant.builtin");
    }

    #[test]
    fn the_jsonc_grammar_colours_comments() {
        let tokens = kinds("jsonc", "{\n  // note\n  \"key\": true\n}");
        assert!(
            tokens
                .iter()
                .any(|(text, kind)| text.contains("// note") && kind == "comment"),
            "{tokens:?}"
        );
    }
}
