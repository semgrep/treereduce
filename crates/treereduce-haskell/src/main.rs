use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_haskell::LANGUAGE.into(),
        tree_sitter_haskell::NODE_TYPES,
        HashMap::new(),
    )
}
