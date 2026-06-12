use rustlens::metrics;
use rustlens::report;
use rustlens::ui;
use rustlens::RustLens;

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
        ui::run(report)?;
    } else {
        match cli.format.as_str() {
            "json" => {
                let json = serde_json::to_string_pretty(&report)?;

                if let Some(output) = cli.output {
                    std::fs::write(output, json)?;
                } else {
                    println!("{}", json);
                }
            }

            "csv" => {
                let csv = report::exporter::to_csv(&report)?;

                if let Some(output) = cli.output {
                    std::fs::write(output, csv)?;
                } else {
                    println!("{}", csv);
                }
            }

            _ => {
                // 默认表格输出
                print_table_report(&report);

                // 自动生成 Dashboard 使用的 report.json
                let json = serde_json::to_string_pretty(&report)?;
                std::fs::write("report.json", json)?;

                println!("Report saved to report.json");
            }
        }
    }

    Ok(())
}

// --------- 输出函数，独立在 main 外部 ---------
fn print_table_report(report: &metrics::HealthReport) {
    println!();
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                        RustLens v1.0                        ║");
    println!("║              Rust Project Health Analyzer                   ║");
    println!("╚══════════════════════════════════════════════════════════════╝");

    let status = match report.overall_score {
        80..=100 => "EXCELLENT",
        60..=79 => "GOOD",
        40..=59 => "WARNING",
        _ => "CRITICAL",
    };

    println!();
    println!("┌──────────────────────────────────────────────────────────────┐");
    println!(
        "│ Overall Score                                      {:>3}/100 │",
        report.overall_score
    );
    println!(
        "│ Project Status                               {:>10} │",
        status
    );
    println!("└──────────────────────────────────────────────────────────────┘");

    println!();
    println!("Project Summary");
    println!("──────────────────────────────────────────────────────────────");
    println!("Issues Found          : {}", report.code_smells.len());
    println!("Recommendations       : {}", report.recommendations.len());

    println!();
    println!("Git Repository Analysis");
    println!("──────────────────────────────────────────────────────────────");
    println!("Total commits         : {}", report.git_stats.total_commits);
    println!(
        "Contributors          : {}",
        report.git_stats.total_contributors
    );
    println!(
        "First commit date     : {:?}",
        report.git_stats.first_commit_date
    );
    println!(
        "Last commit date      : {:?}",
        report.git_stats.last_commit_date
    );
    println!(
        "Top contributors      : {:?}",
        report.git_stats.contributors
    );
    println!(
        "Commits by month      : {:?}",
        report.git_stats.commits_by_month
    );

    println!();
    println!("Rust Code Analysis");
    println!("──────────────────────────────────────────────────────────────");
    println!(
        "Total files           : {}",
        report.rust_metrics.total_files
    );
    println!(
        "Total lines           : {}",
        report.rust_metrics.total_lines
    );
    println!(
        "Structs               : {}",
        report.rust_metrics.struct_count
    );
    println!("Enums                 : {}", report.rust_metrics.enum_count);
    println!(
        "Traits                : {}",
        report.rust_metrics.trait_count
    );
    println!("Impl blocks           : {}", report.rust_metrics.impl_count);
    println!("Functions             : {}", report.rust_metrics.fn_count);
    println!(
        "unwrap() calls        : {}",
        report.rust_metrics.unwrap_count
    );
    println!(
        "expect() calls        : {}",
        report.rust_metrics.expect_count
    );
    println!(
        "clone() calls         : {}",
        report.rust_metrics.clone_count
    );
    println!(
        "loop clone() calls    : {}",
        report.rust_metrics.loop_clone_count
    );
    println!(
        "collect() calls       : {}",
        report.rust_metrics.collect_count
    );
    println!(
        "unsafe blocks         : {}",
        report.rust_metrics.unsafe_count
    );
    println!("Rc usage              : {}", report.rust_metrics.rc_count);
    println!("Arc usage             : {}", report.rust_metrics.arc_count);
    println!(
        "RefCell usage         : {}",
        report.rust_metrics.refcell_count
    );
    println!(
        "Mutex usage           : {}",
        report.rust_metrics.mutex_count
    );

    println!();
    println!("Health Metrics");
    println!("──────────────────────────────────────────────────────────────");
    print_metric("Safety", report.rust_health.safety_score);
    print_metric("Performance", report.rust_health.performance_score);
    print_metric("Maintainability", report.rust_health.maintainability_score);
    print_metric("Rust Idioms", report.rust_health.idiom_score);

    if !report.code_smells.is_empty() {
        println!();
        println!("Detected Issues ({})", report.code_smells.len());
        println!("──────────────────────────────────────────────────────────────");

        for smell in &report.code_smells {
            let icon = match smell.severity {
                metrics::Severity::Critical => "🔥",
                metrics::Severity::High => "❌",
                metrics::Severity::Medium => "⚠️",
                metrics::Severity::Low => "ℹ️",
            };

            let level = match smell.severity {
                metrics::Severity::Critical => "CRITICAL",
                metrics::Severity::High => "HIGH",
                metrics::Severity::Medium => "MEDIUM",
                metrics::Severity::Low => "LOW",
            };

            println!("{} {:<8} {:<15} {}", icon, level, smell.file, smell.message);
        }
    }

    if !report.recommendations.is_empty() {
        println!();
        println!("Recommendations");
        println!("──────────────────────────────────────────────────────────────");

        for rec in &report.recommendations {
            println!("• {}", rec);
        }
    }

    println!();
    println!("──────────────────────────────────────────────────────────────");
    println!("Analysis completed successfully");
    println!("──────────────────────────────────────────────────────────────");
    println!();
}

fn print_metric(name: &str, score: u8) {
    let filled = (score as usize / 10).min(10);

    let bar = "■".repeat(filled) + &"□".repeat(10 - filled);

    println!("{:<18} [{}] {:>3}/100", name, bar, score);
}
