use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_bash::LANGUAGE.into(),
        tree_sitter_bash::NODE_TYPES,
        HashMap::new(),
    )
}
