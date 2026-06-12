use super::{CodeSmell, HealthReport, RustHealth, Severity};
use crate::rust::RustMetrics;

/// 生成健康报告
use crate::git::GitStats;

pub fn generate_report(
    git_stats: &GitStats,
    rust_metrics: &RustMetrics,
) -> HealthReport{
    let mut code_smells = Vec::new();
    let mut recommendations = Vec::new();

    // 安全性异味
    if rust_metrics.unwrap_count > 0 {
        code_smells.push(CodeSmell {
            severity: Severity::High,
            file: "多处".to_string(),
            line: None,
            message: format!("发现 {} 次 unwrap()", rust_metrics.unwrap_count),
        });
        recommendations.push("⚠️ 使用 ? 运算符替代 unwrap()".to_string());
    }

    if rust_metrics.expect_count > 0 {
        code_smells.push(CodeSmell {
            severity: Severity::Medium,
            file: "多处".to_string(),
            line: None,
            message: format!("发现 {} 次 expect()", rust_metrics.expect_count),
        });
        recommendations.push("💡 检查 expect() 的安全性".to_string());
    }

    if rust_metrics.unsafe_count > 0 {
        code_smells.push(CodeSmell {
            severity: Severity::High,
            file: "多处".to_string(),
            line: None,
            message: format!("发现 {} 个 unsafe 块", rust_metrics.unsafe_count),
        });
        recommendations.push("🔴 每个 unsafe 块应有 safety 注释".to_string());
    }

    // 性能异味
    if rust_metrics.clone_count > 0 {
        code_smells.push(CodeSmell {
            severity: Severity::Medium,
            file: "多处".to_string(),
            line: None,
            message: format!("发现 {} 次 clone()", rust_metrics.clone_count),
        });
        recommendations.push("💡 尽量使用引用避免不必要的 clone".to_string());
    }

    if rust_metrics.loop_clone_count > 0 {
        code_smells.push(CodeSmell {
            severity: Severity::High,
            file: "多处".to_string(),
            line: None,
            message: format!("循环中发现 {} 次 clone()", rust_metrics.loop_clone_count),
        });
        recommendations.push("⚡ 循环中避免 clone，优先使用引用".to_string());
    }

    if rust_metrics.collect_count > 0 {
        code_smells.push(CodeSmell {
            severity: Severity::Medium,
            file: "多处".to_string(),
            line: None,
            message: format!("发现 {} 次 collect()", rust_metrics.collect_count),
        });
        recommendations.push("💡 避免多余的 collect() 分配".to_string());
    }

    if rust_metrics.string_alloc_count > 0 {
        code_smells.push(CodeSmell {
            severity: Severity::Medium,
            file: "多处".to_string(),
            line: None,
            message: format!("发现 {} 次 String/format 分配", rust_metrics.string_alloc_count),
        });
        recommendations.push("💡 减少频繁 String 分配".to_string());
    }

    let safety_score = calculate_safety_score(rust_metrics);
    let performance_score = calculate_performance_score(rust_metrics);
    let maintainability_score = calculate_maintainability_score(rust_metrics);
    let idiom_score = calculate_idiom_score(rust_metrics);

    let rust_health = RustHealth {
        safety_score,
        performance_score,
        maintainability_score,
        idiom_score,
    };

    let overall_score = ((safety_score as f32 * 0.35)
        + (performance_score as f32 * 0.25)
        + (maintainability_score as f32 * 0.2)
        + (idiom_score as f32 * 0.2))
        .round() as u8;

    HealthReport {
        overall_score,
        rust_health,

        code_smells,
        recommendations,

        git_stats: git_stats.clone(),
        rust_metrics: rust_metrics.clone(),
    }
}

// ----------------- 评分计算 -----------------
fn calculate_safety_score(metrics: &RustMetrics) -> u8 {
    let mut score: i32 = 100;
    score -= (metrics.unsafe_count * 15) as i32;
    score -= ((metrics.unwrap_count / 5) * 5) as i32;
    score -= ((metrics.expect_count / 5) * 5) as i32;
    score.max(0).min(100) as u8
}

fn calculate_performance_score(metrics: &RustMetrics) -> u8 {
    let mut score: i32 = 100;
    score -= (metrics.clone_count * 2) as i32;
    score -= (metrics.loop_clone_count * 5) as i32;
    score -= (metrics.collect_count * 3) as i32;
    score -= (metrics.string_alloc_count * 2) as i32;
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