use super::{CodeSmell, HealthReport, RustHealth, Severity};
use crate::git::GitStats;
use crate::rust::RustMetrics;

pub fn generate_report(_git_stats: &GitStats, rust_metrics: &RustMetrics) -> HealthReport {
    let mut code_smells = Vec::new();
    let mut recommendations = Vec::new();

    if rust_metrics.unwrap_count > 50 {
        code_smells.push(CodeSmell {
            severity: Severity::High,
            file: "多处".to_string(),
            line: None,
            message: format!("发现 {} 次 unwrap() 调用，可能导致 panic", rust_metrics.unwrap_count),
        });
        recommendations.push("⚠️ 建议将 unwrap() 替换为 ? 运算符".to_string());
    }

    let clone_ratio = rust_metrics.clone_count as f64 / rust_metrics.total_lines.max(1) as f64;
    if clone_ratio > 0.05 {
        code_smells.push(CodeSmell {
            severity: Severity::Medium,
            file: "多处".to_string(),
            line: None,
            message: format!("发现 {} 次 clone() 调用", rust_metrics.clone_count),
        });
        recommendations.push("💡 考虑使用引用 (&) 来避免不必要的 clone".to_string());
    }

    if rust_metrics.unsafe_count > 0 {
        code_smells.push(CodeSmell {
            severity: Severity::High,
            file: "多处".to_string(),
            line: None,
            message: format!("发现 {} 处 unsafe 代码块", rust_metrics.unsafe_count),
        });
        recommendations.push("🔴 每个 unsafe 块都应该有 safety 注释".to_string());
    }

    let safety_score = calculate_safety_score(rust_metrics);
    let performance_score = calculate_performance_score(rust_metrics);
    let maintainability_score = calculate_maintainability_score(rust_metrics);
    let idiom_score = calculate_idiom_score(rust_metrics);

    let overall_score = (safety_score + performance_score + maintainability_score + idiom_score) / 4;

    HealthReport {
        overall_score,
        rust_health: RustHealth {
            safety_score,
            performance_score,
            maintainability_score,
            idiom_score,
        },
        code_smells,
        recommendations,
    }
}

fn calculate_safety_score(metrics: &RustMetrics) -> u8 {
    let mut score: i32 = 100;
    score -= (metrics.unwrap_count / 5) as i32;
    score -= (metrics.expect_count / 3) as i32;
    score -= (metrics.unsafe_count * 15) as i32;
    score.max(0).min(100) as u8
}

fn calculate_performance_score(metrics: &RustMetrics) -> u8 {
    let mut score: i32 = 100;
    let clone_ratio = metrics.clone_count as f64 / metrics.total_lines.max(1) as f64;
    score -= (clone_ratio * 200.0) as i32;
    score.max(0).min(100) as u8
}

fn calculate_maintainability_score(metrics: &RustMetrics) -> u8 {
    let mut score: i32 = 100;
    let total_types = metrics.struct_count + metrics.enum_count + metrics.trait_count;
    if total_types > 0 && metrics.impl_count < total_types {
        score -= 10;
    }
    score.max(0).min(100) as u8
}

fn calculate_idiom_score(metrics: &RustMetrics) -> u8 {
    let mut score: i32 = 100;
    if metrics.rc_count > 10 || metrics.refcell_count > 10 {
        score -= 15;
    }
    score.max(0).min(100) as u8
}