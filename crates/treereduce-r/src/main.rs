use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_r::LANGUAGE.into(),
        tree_sitter_r::NODE_TYPES,
        HashMap::new(),
    )
}
