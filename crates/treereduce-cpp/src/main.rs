use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_cpp::LANGUAGE.into(),
        tree_sitter_cpp::NODE_TYPES,
        HashMap::new(),
    )
}
