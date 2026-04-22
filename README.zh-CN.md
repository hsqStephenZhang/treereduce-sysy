# treereduce-sysy

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

一个快速、并行、语法感知的 SysY 语言程序精简工具。基于 [treereduce](https://github.com/dtolnay/treereduce) 构建。

## 功能特性

- **语法感知**：使用 [tree-sitter-sysy](https://github.com/hsqStephenZhang/tree-sitter-sysy) 解析代码结构，确保每次精简尝试都能生成符合语法（或更接近合法语法）的 SysY 程序。
- **并行执行**：利用多核处理器，通过并行运行多个“趣味性检查”（interestingness checks）来加速精简过程。
- **智能替换**：经过专门配置，可以将代码块替换为 `{}`，数字替换为 `0`，以及将语句替换为最小等价形式，从而快速获得最小测试用例。

## 工作原理

`treereduce-sysy` 通过迭代简化源程序的抽象语法树（AST）来工作：

1. **解析**：使用 [tree-sitter-sysy](https://github.com/hsqStephenZhang/tree-sitter-sysy) 构建 SysY 代码的 AST。
2. **精简轮次**：执行多个轮次，尝试进行以下操作：
    - **删除节点**：删除语法的可选部分（例如：函数参数、语句）。
    - **替换节点**：用更简单的结构替换复杂的结构（例如：将任何表达式替换为 `0`，或将代码块替换为 `{}`）。
3. **趣味性测试**：对于每个候选的精简方案，执行用户提供的命令。如果该命令仍然认为程序是“有趣的”（通常返回退出码 0），则接受该精简。
4. **并行化**：并发测试多个独立的精简尝试，显著缩短寻找最小测试用例所需的时间。
5. **不动点迭代**：持续进行该过程，直到无法再进行任何保持“有趣”属性的精简为止。

## 安装

确保你已经安装了 [Rust](https://www.rust-lang.org/) 和 `cargo`。

```bash
git clone https://github.com/hsqStephenZhang/treereduce-sysy
cd treereduce-sysy
cargo install --path .
```

## 使用方法

`treereduce-sysy` 根据“趣味性检查”命令来精简源文件。

```bash
treereduce-sysy [OPTIONS] --source <FILE> <CMD>...
```

`<CMD>` 是一个命令，如果程序“有趣”（例如触发了特定的 bug），该命令应返回退出码 0（默认）。你可以使用 `@@` 作为临时文件路径的占位符。

### 示例

#### 精简导致编译器崩溃的文件

```bash
treereduce-sysy -s bug.sy -- ./compiler @@
```

#### 精简产生错误输出的文件

```bash
treereduce-sysy -s bug.sy -- ./check_output.sh @@
```

其中 `check_output.sh` 可能如下所示：

```bash
#!/bin/bash
./compiler $1 -o out.s && \
qemu-riscv64 out.s < input.txt > output.txt && \
diff output.txt expected.txt
```

### 选项

- `-s, --source <FILE>`：要精简的 SysY 源文件。
- `-j, --jobs <N>`：并行线程数（默认为 CPU 核心数）。
- `-o, --output <FILE>`：精简后的输出文件（默认为 `treereduce.out`）。
- `--stable`：持续运行精简轮次，直到无法进一步精简。
- `--fast`：执行快速精简，减少轮次。
- `--help`：查看所有可用选项。

## 许可证

本项目采用 MIT 许可证 - 详见 [LICENSE](LICENSE) 文件（如果可用，否则默认为 MIT）。
