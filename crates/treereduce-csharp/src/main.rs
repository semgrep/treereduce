use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_c_sharp::LANGUAGE.into(),
        tree_sitter_c_sharp::NODE_TYPES,
        HashMap::new(),
    )
}
