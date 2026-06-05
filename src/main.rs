use rustlens::RustLens;
use rustlens::report;
use rustlens::ui;
use rustlens::metrics;

use anyhow::Result;
use std::path::PathBuf;

// 简化版 CLI，不使用 clap 避免额外依赖
struct Cli {
    path: PathBuf,
    format: String,
    output: Option<PathBuf>,
    tui: bool,
}

fn main() -> Result<()> {
    // 解析命令行参数
    let args: Vec<String> = std::env::args().collect();
    let mut cli = Cli {
        path: PathBuf::from("."),
        format: "table".to_string(),
        output: None,
        tui: false,
    };

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--format" | "-f" => {
                if i + 1 < args.len() {
                    cli.format = args[i + 1].clone();
                    i += 1;
                }
            }
            "--output" | "-o" => {
                if i + 1 < args.len() {
                    cli.output = Some(PathBuf::from(&args[i + 1]));
                    i += 1;
                }
            }
            "--tui" | "-t" => {
                cli.tui = true;
            }
            arg => {
                if !arg.starts_with('-') {
                    cli.path = PathBuf::from(arg);
                }
            }
        }
        i += 1;
    }

    // 验证路径
    if !cli.path.exists() {
        anyhow::bail!("路径不存在: {}", cli.path.display());
    }

    let lens = RustLens::new(cli.path.to_string_lossy().to_string());
    let report = lens.analyze()?;

    if cli.tui {
        // 启动 TUI 模式
        ui::run(report)?;  // ← 加上 ?
    } else {
        // 命令行输出模式
        match cli.format.as_str() {
            "json" => {
                let json = serde_json::to_string_pretty(&report)?;  // ← 加上 ? 和 let
                if let Some(output) = cli.output {
                    std::fs::write(output, json)?;  // ← 加上 ?
                } else {
                    println!("{}", json);
                }
            }
            "csv" => {
                // CSV 导出逻辑
                let csv = report::exporter::to_csv(&report)?;  // ← 加上 ? 和 let
                if let Some(output) = cli.output {
                    std::fs::write(output, csv)?;  // ← 加上 ?
                } else {
                    println!("{}", csv);
                }
            }
            _ => {
                // 默认表格输出
                print_table_report(&report);
            }
        }
    }

    Ok(())
}

fn print_table_report(report: &metrics::HealthReport) {
    println!("\n╔══════════════════════════════════════════════════════════════════╗");
    println!("║                        🔬 RustLens 分析报告                        ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    // 健康评分
    let score_char = match report.overall_score {
        80..=100 => "🟢",
        60..=79 => "🟡",
        _ => "🔴",
    };
    println!("📊 整体健康评分: {} {}/100", score_char, report.overall_score);

    // 各维度评分
    println!("\n📈 各维度评分:");
    print_score_line("🔒 安全性", report.rust_health.safety_score);
    print_score_line("⚡ 性能", report.rust_health.performance_score);
    print_score_line("🔧 可维护性", report.rust_health.maintainability_score);
    print_score_line("🦀 Rust惯用法", report.rust_health.idiom_score);

    // 代码异味
    if !report.code_smells.is_empty() {
        println!("\n⚠️  发现 {} 个代码异味:", report.code_smells.len());
        for smell in &report.code_smells {
            let severity_mark = match smell.severity {
                rustlens::metrics::Severity::Critical => "🔴🔴",
                rustlens::metrics::Severity::High => "🔴",
                rustlens::metrics::Severity::Medium => "🟡",
                rustlens::metrics::Severity::Low => "🟢",
            };
            println!("   {} [{}] {}", severity_mark, smell.file, smell.message);
        }
    }

    // 建议
    if !report.recommendations.is_empty() {
        println!("\n💡 改进建议:");
        for rec in &report.recommendations {
            println!("   • {}", rec);
        }
    }

    println!();
}

fn print_score_line(name: &str, score: u8) {
    let filled = (score as usize / 5).min(20);
    let bar = "█".repeat(filled) + &"░".repeat(20 - filled);
    let color = if score >= 80 { "🟢" } else if score >= 60 { "🟡" } else { "🔴" };
    println!("   {}: {} █{} {}/100", name, color, bar, score);
}