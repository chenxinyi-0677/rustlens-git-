use crate::metrics::{HealthReport, Severity};
use ratatui::{
    layout::Rect,
    style::Color,
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

pub fn render_overview(f: &mut Frame, area: Rect, report: &HealthReport) {
    let chunks = ratatui::layout::Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints(
            [
                ratatui::layout::Constraint::Length(3),

                ratatui::layout::Constraint::Length(3),

                ratatui::layout::Constraint::Min(0),

            ]
            .as_ref(),
        )
        .split(area);

    // 健康评分
    let score_color = if report.overall_score >= 80 {
        Color::Green
    } else if report.overall_score >= 60 {
        Color::Yellow
    } else {
        Color::Red
    };

    let score_gauge = ratatui::widgets::Gauge::default()
        .block(Block::default().title("整体健康评分").borders(Borders::ALL))
        .gauge_style(ratatui::style::Style::default().fg(score_color))
        .percent(report.overall_score as u16);
    f.render_widget(score_gauge, chunks[0]);

    // 各维度评分
    let dimensions = vec![
        format!("安全性: {}/100", report.rust_health.safety_score),
        format!("性能: {}/100", report.rust_health.performance_score),
        format!("可维护性: {}/100", report.rust_health.maintainability_score),
        format!("Rust惯用法: {}/100", report.rust_health.idiom_score),
    ];

    let list = List::new(dimensions)
        .block(Block::default().title("各维度评分").borders(Borders::ALL))
        .style(ratatui::style::Style::default().fg(Color::Cyan));
    f.render_widget(list, chunks[1]);
}

pub fn render_rust_metrics(f: &mut Frame, area: Rect, _report: &HealthReport) {
    let metrics_text = vec![
        "Rust 代码统计:",
        "",
        "  结构体 (struct) 和枚举 (enum) 是 Rust 的核心抽象",
        "  特质 (trait) 定义了共享行为",
        "",
        "  详细指标需要完整数据传递",
    ];

    let paragraph = Paragraph::new(metrics_text.join("\n"))
        .block(Block::default().title("🦀 Rust 指标").borders(Borders::ALL));
    f.render_widget(paragraph, area);
}

pub fn render_code_smells(f: &mut Frame, area: Rect, report: &HealthReport) {
    let items: Vec<ListItem> = report
        .code_smells
        .iter()
        .map(|smell| {
            let severity_icon = match smell.severity {
                Severity::Critical => "🔴🔴",
                Severity::High => "🔴",
                Severity::Medium => "🟡",
                Severity::Low => "🟢",
            };
            ListItem::new(format!(
                "{} {}: {}",
                severity_icon, smell.file, smell.message
            ))
        })
        .collect();

    let list = List::new(items).block(Block::default().title("⚠️ 代码异味").borders(Borders::ALL));
    f.render_widget(list, area);
}

pub fn render_recommendations(f: &mut Frame, area: Rect, report: &HealthReport) {
    let items: Vec<ListItem> = report
        .recommendations
        .iter()
        .map(|rec| ListItem::new(format!("💡 {}", rec)))
        .collect();

    let list = List::new(items).block(Block::default().title("改进建议").borders(Borders::ALL));
    f.render_widget(list, area);
}
