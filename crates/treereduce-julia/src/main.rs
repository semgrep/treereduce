use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_julia::LANGUAGE.into(),
        tree_sitter_julia::NODE_TYPES,
        HashMap::new(),
    )
}
