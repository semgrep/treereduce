use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_elixir::LANGUAGE.into(),
        tree_sitter_elixir::NODE_TYPES,
        HashMap::new(),
    )
}
