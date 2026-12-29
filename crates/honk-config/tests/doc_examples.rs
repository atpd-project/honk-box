//! Keep the JSON examples of the user documentation inside the schema `honk-box check` accepts.

use honk_config::config::unknown_sing_box_keys;
use honk_config::jsonc::strip_jsonc;

#[test]
fn documented_examples_use_only_known_keys() {
    let doc = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../doc");
    for language in ["en", "zh", "zh-TW"] {
        for page in ["configuration.md", "reference/groups.md"] {
            let path = doc.join(language).join(page);
            let text = std::fs::read_to_string(&path).unwrap();
            let mut examples = 0;
            for block in text.split("```json\n").skip(1) {
                let raw = block.split("```").next().unwrap();
                let value = serde_json::from_str(&strip_jsonc(raw))
                    .unwrap_or_else(|error| panic!("{}: {error}\n{raw}", path.display()));
                let unknown = unknown_sing_box_keys(&value);
                assert!(unknown.is_empty(), "{}: {unknown:?}\n{raw}", path.display());
                examples += 1;
            }
            assert!(examples > 0, "no example in {}", path.display());
        }
    }
}
