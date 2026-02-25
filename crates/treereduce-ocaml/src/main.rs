use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_ocaml::LANGUAGE_OCAML.into(),
        tree_sitter_ocaml::OCAML_NODE_TYPES,
        HashMap::new(),
    )
}
