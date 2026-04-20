use std::collections::HashMap;

use anyhow::Result;

fn main() -> Result<()> {
    treereduce::cli::main(
        tree_sitter_sysy::LANGUAGE.into(),
        tree_sitter_sysy::NODE_TYPES,
        // ("parameter_declaration", &["int x"][..]),
        HashMap::from([
            ("block", &["{}"][..]),
            ("number", &["0"][..]),
            ("return_stmt", &["return 0;", "return;"][..]),
            ("init_val", &["0"][..]),
            ("const_init_val", &["0"][..]),
            ("exp_stmt", &[";"][..]),
            // Notes:
            //
            // - function_def is optional wherever it appears, no need to replace
            // - func_params is optional in function_def, so it can be removed directly
            // - condition/expression replacements handled by child removal
        ]),
    )
}
