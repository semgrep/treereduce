use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_zig::LANGUAGE.into(),
        tree_sitter_zig::NODE_TYPES,
        HashMap::new(),
    )
}
