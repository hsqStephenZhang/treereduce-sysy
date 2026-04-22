# treereduce-sysy

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

A fast, parallel, syntax-aware program reducer for the SysY language. Built on top of [treereduce](https://github.com/dtolnay/treereduce).

## Features

- **Syntax-Aware**: Uses [tree-sitter-sysy](https://github.com/hsqStephenZhang/tree-sitter-sysy) to understand the structure of your code, ensuring that every reduction step results in a syntactically valid (or closer to valid) SysY program.
- **Parallel Execution**: Leverages multi-core processors to speed up the reduction process by running multiple interestingness checks in parallel.
- **Smart Replacements**: Specifically configured to replace blocks with `{}`, numbers with `0`, and statements with minimal equivalents to reach a minimal test case quickly.

## How it works

`treereduce-sysy` operates by iteratively simplifying the Abstract Syntax Tree (AST) of the source program:

1. **Parsing**: Uses [tree-sitter-sysy](https://github.com/hsqStephenZhang/tree-sitter-sysy) to build an AST of the SysY code.
2. **Reduction Passes**: It performs several passes, attempting to:
    - **Remove nodes**: Deleting optional parts of the syntax (e.g., function parameters, statements).
    - **Replace nodes**: Substituting complex structures with simpler ones (e.g., replacing any expression with `0`, or a block with `{}`).
3. **Interestingness Test**: For each candidate reduction, it executes the user-provided command. If the command still reports the program as "interesting" (usually exit code 0), the reduction is accepted.
4. **Parallelism**: It tests multiple independent reductions concurrently, significantly reducing the time required to find a minimal test case.
5. **Fixed-point**: The process continues until no further reductions can be made that preserve the "interesting" property.

## Installation

Ensure you have [Rust](https://www.rust-lang.org/) and `cargo` installed.

```bash
git clone https://github.com/hsqStephenZhang/treereduce-sysy
cd treereduce-sysy
cargo install --path .
```

## Usage

`treereduce-sysy` reduces a source file based on an "interestingness check" command.

```bash
treereduce-sysy [OPTIONS] --source <FILE> <CMD>...
```

The `<CMD>` is a command that exits with code 0 (by default) if the program is "interesting" (e.g., it triggers a specific bug). You can use `@@` as a placeholder for the temporary file path.

### Examples

#### Reduce a file that causes a compiler crash

```bash
treereduce-sysy -s bug.sy -- ./compiler @@
```

#### Reduce a file that produces wrong output

```bash
treereduce-sysy -s bug.sy -- ./check_output.sh @@
```

Where `check_output.sh` might look like:

```bash
#!/bin/bash
./compiler $1 -o out.s && \
qemu-riscv64 out.s < input.txt > output.txt && \
diff output.txt expected.txt
```

### Options

- `-s, --source <FILE>`: The SysY source file to reduce.
- `-j, --jobs <N>`: Number of parallel threads (default: number of CPUs).
- `-o, --output <FILE>`: Where to write the reduced file (default: `treereduce.out`).
- `--stable`: Run reduction passes until no further progress can be made.
- `--fast`: Perform a quick reduction with fewer passes.
- `--help`: See all available options.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details (if available, otherwise it defaults to MIT).
