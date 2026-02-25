use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_ruby::LANGUAGE.into(),
        tree_sitter_ruby::NODE_TYPES,
        HashMap::new(),
    )
}
