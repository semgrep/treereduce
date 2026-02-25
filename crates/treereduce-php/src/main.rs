use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_php::LANGUAGE_PHP.into(),
        tree_sitter_php::PHP_NODE_TYPES,
        HashMap::new(),
    )
}
