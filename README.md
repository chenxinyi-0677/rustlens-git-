RustLens
🔬 Rust 项目代码健康分析工具

RustLens 是一个基于 Rust 语言开发的代码健康分析工具，通过对 Git 仓库历史和 Rust 源代码的深度分析，从安全性、性能、可维护性和 Rust 惯用法四个维度评估项目健康状况，并生成详细的代码异味报告和优化建议。

✨ 功能特性
📊 Git 仓库分析：统计提交总数、贡献者信息、月度提交趋势、首次/最后提交日期

🦀 Rust 代码分析：扫描 struct、enum、trait、impl、fn 等语法元素，检测 unsafe 块、unwrap、expect、clone、collect 等函数调用

💊 健康评分体系：从安全性、性能、可维护性、Rust 惯用法四个维度量化评分，加权计算总体健康分数

🔍 代码异味检测：自动识别 9+ 种常见 Rust 代码问题，按严重级别分类

💡 优化建议生成：针对每个检测到的问题提供具体的改进建议

📈 趋势预测：基于历史健康评分，使用线性回归预测未来 7 天和 30 天的健康变化趋势

🔥 变更影响分析：识别项目中的热点文件、热点模块和稳定模块，生成模块热力图

📊 项目演化分析：判断开发阶段、活跃趋势，识别最活跃月份

📤 多格式输出：支持终端表格、JSON、CSV、TUI 交互界面、Web Dashboard 可视化

🚀 快速开始
前置要求
Rust 1.70 或更高版本

Cargo 包管理器

Git（用于仓库分析）

安装
方式一：从源码构建
bash
# 克隆仓库
git clone https://github.com/chenxinyi-0677/rustlens-git-.git
cd rustlens

# 构建 Release 版本
cargo build --release

# 安装到系统路径（可选）
cargo install --path .
方式二：直接运行
bash
# 使用 cargo run 直接运行
cargo run -- [OPTIONS] [PATH]
基础用法
bash
# 分析当前目录下的 Rust 项目
rustlens .

# 分析指定路径的项目
rustlens /path/to/your/rust/project

# 生成 JSON 格式报告
rustlens . --format json

# 生成 CSV 格式报告
rustlens . --format csv --output report.csv

# 启动 TUI 交互界面
rustlens . --tui

# 查看帮助
rustlens --help
📖 命令行选项
参数	简写	说明	默认值
--format	-f	输出格式：table、json、csv	table
--output	-o	输出文件路径	标准输出
--tui	-t	启动 TUI 交互界面	false
<PATH>	-	要分析的项目路径	当前目录
📊 输出方式
1. 终端表格输出
默认输出方式，在终端中以美观的表格形式展示所有分析结果：

text
╔══════════════════════════════════════════════════════════════╗
║                        RustLens v1.0                        ║
║              Rust Project Health Analyzer                   ║
╚══════════════════════════════════════════════════════════════╝

┌──────────────────────────────────────────────────────────────┐
│ Overall Score                                      75/100 │
│ Project Status                                   GOOD      │
└──────────────────────────────────────────────────────────────┘
...
2. JSON 输出
使用 --format json 生成结构化的 JSON 报告，便于与其他工具集成：

bash
rustlens . --format json > report.json
3. CSV 输出
使用 --format csv 导出核心指标为 CSV 格式，便于在电子表格软件中分析：

bash
rustlens . --format csv --output metrics.csv
4. TUI 交互界面
使用 --tui 启动终端交互界面：

bash
rustlens . --tui
快捷键：

h：切换到下一个标签页

l：切换到上一个标签页

q：退出 TUI

5. Web Dashboard
运行 rustlens . 会在当前目录自动生成 report.json 文件，用浏览器打开 dashboard.html 即可查看可视化报告。

🏗️ 项目结构
text
rustlens/
├── Cargo.toml                    # 项目配置
├── dashboard.html                # Web Dashboard
├── src/
│   ├── main.rs                   # CLI 入口
│   ├── lib.rs                    # 库入口
│   ├── git/                      # Git 分析模块
│   │   ├── analyzer.rs           # 仓库分析
│   │   ├── evolution.rs          # 演化趋势
│   │   └── change_impact.rs      # 变更影响
│   ├── rust/                     # Rust 分析模块
│   │   ├── mod.rs                # 数据结构
│   │   └── analyzer.rs           # AST 解析 + 模式匹配
│   ├── metrics/                  # 健康评分模块
│   │   ├── mod.rs                # 报告数据结构
│   │   ├── health.rs             # 评分算法
│   │   └── trend.rs              # 趋势预测
│   ├── report/                   # 报告导出
│   │   └── exporter.rs           # CSV 导出
│   └── ui/                       # TUI 界面
│       ├── mod.rs                # 主循环
│       ├── app.rs                # 状态管理
│       └── widgets.rs            # 组件渲染
└── report.json                   # 运行时生成的报告
🧮 评分算法
四个维度评分
维度	权重	扣分项	加分项
安全性	35%	unsafe 块、unwrap()、expect()	-
性能	25%	clone()、循环 clone()、collect()、String 分配	-
可维护性	20%	impl 与类型比例低、Rc/RefCell	-
Rust 惯用法	20%	Rc/RefCell、unwrap()	trait、impl、Arc
总体评分
text
overall_score = safety × 0.35 + performance × 0.25 + maintainability × 0.20 + idiom × 0.20
项目状态
分数范围	状态
80-100	EXCELLENT
60-79	GOOD
40-59	WARNING
0-39	CRITICAL
🔧 技术栈
组件	技术
语言	Rust
Git 操作	git2-rs
代码解析	syn (Rust AST)
序列化	serde + serde_json
CSV 导出	csv
TUI 界面	ratatui + crossterm
Web 前端	Chart.js
错误处理	anyhow
日期时间	chrono
📝 示例报告
检测到的代码异味示例
严重级别	文件	问题描述
🔴 High	多处	发现 5 次 unwrap()
🟡 Medium	多处	发现 3 次 clone()
🔴 High	多处	发现 2 个 unsafe 块
🟡 Medium	多处	发现 8 次 String/format 分配
优化建议示例
text
💡 使用 ? 运算符替代 unwrap()
💡 尽量使用引用避免不必要的 clone
💡 每个 unsafe 块应有 safety 注释
💡 减少频繁 String 分配
💡 循环中避免 clone，优先使用引用
