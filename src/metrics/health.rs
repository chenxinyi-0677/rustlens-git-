use super::{CodeSmell, HealthReport, RustHealth, Severity};
use crate::git::GitStats;
use crate::rust::RustMetrics;
use crate::metrics::trend::TrendPrediction;
use crate::metrics::trend::predict;
use crate::git::evolution::{analyze_project_evolution, ProjectEvolution};
use crate::git::change_impact::{ChangeImpact, analyze_change_impact};
pub fn generate_report(git_stats: &GitStats, rust_metrics: &RustMetrics,repo_path: &str,) -> HealthReport {
    let mut code_smells = Vec::new();
    let mut recommendations = Vec::new();

    if rust_metrics.unwrap_count > 0 {
        add_smell(
            &mut code_smells,
            &mut recommendations,
            Severity::High,
            format!("发现 {} 次 unwrap()", rust_metrics.unwrap_count),
            "⚠️ 使用 ? 运算符替代 unwrap()",
        );
    }

    if rust_metrics.expect_count > 0 {
        add_smell(
            &mut code_smells,
            &mut recommendations,
            Severity::Medium,
            format!("发现 {} 次 expect()", rust_metrics.expect_count),
            "💡 检查 expect() 的安全性",
        );
    }

    if rust_metrics.unsafe_count > 0 {
        add_smell(
            &mut code_smells,
            &mut recommendations,
            Severity::High,
            format!("发现 {} 个 unsafe 块", rust_metrics.unsafe_count),
            "🔴 每个 unsafe 块应有 safety 注释",
        );
    }

    if rust_metrics.clone_count > 0 {
        add_smell(
            &mut code_smells,
            &mut recommendations,
            Severity::Medium,
            format!("发现 {} 次 clone()", rust_metrics.clone_count),
            "💡 尽量使用引用避免不必要的 clone",
        );
    }

    if rust_metrics.loop_clone_count > 0 {
        add_smell(
            &mut code_smells,
            &mut recommendations,
            Severity::High,
            format!("循环中发现 {} 次 clone()", rust_metrics.loop_clone_count),
            "⚡ 循环中避免 clone，优先使用引用",
        );
    }

    if rust_metrics.collect_count > 0 {
        add_smell(
            &mut code_smells,
            &mut recommendations,
            Severity::Medium,
            format!("发现 {} 次 collect()", rust_metrics.collect_count),
            "💡 避免多余的 collect() 分配",
        );
    }

    if rust_metrics.string_alloc_count > 0 {
        add_smell(
            &mut code_smells,
            &mut recommendations,
            Severity::Medium,
            format!(
                "发现 {} 次 String/format 分配",
                rust_metrics.string_alloc_count
            ),
            "💡 减少频繁 String 分配",
        );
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
    let current = overall_score as i32;

    let score_history = vec![
        (current - 4).max(0),
        (current - 2).max(0),
        current,
    ];
    let trend_prediction = predict(&score_history);
    let project_evolution = if let Ok(repo) = git2::Repository::open(repo_path) {
        if let Ok(mut revwalk) = repo.revwalk() {
            let _ = revwalk.push_head();

            let commits: Vec<_> = revwalk
                .filter_map(|oid| oid.ok())
                .filter_map(|oid| repo.find_commit(oid).ok())
                .collect();

            analyze_project_evolution(&commits)
        } else {
            ProjectEvolution{
                development_stage: "Unknown".into(),
                avg_commits_per_week: 0.0,
                peak_month: "-".into(),
                activity_trend: "-".into(),
            }
        }
    } else {
        ProjectEvolution {
            development_stage: "Unknown".into(),
            avg_commits_per_week: 0.0,
            peak_month: "-".into(),
            activity_trend: "-".into(),
        }
    };
    let change_impact = if let Ok(repo) = git2::Repository::open(repo_path) {
        analyze_change_impact(repo_path)
    } else {
        ChangeImpact {
            hot_files: vec![],
            hot_modules: vec![],
            stable_modules: vec![],
            module_heatmap: vec![],
        }
    };
    HealthReport {
        overall_score,
        rust_health,
        code_smells,
        recommendations,
        git_stats: git_stats.clone(),
        rust_metrics: rust_metrics.clone(),
        trend_prediction,
        project_evolution,
        change_impact,

    }
}

fn add_smell(
    code_smells: &mut Vec<CodeSmell>,
    recommendations: &mut Vec<String>,
    severity: Severity,
    message: String,
    recommendation: &str,
) {
    code_smells.push(CodeSmell {
        severity,
        file: "多处".to_string(),
        line: None,
        message,
    });
    recommendations.push(recommendation.to_string());
}

fn calculate_safety_score(m: &RustMetrics) -> u8 {
    let mut score = 100.0;

    score -= (m.unsafe_count.min(3) as f64) * 15.0;
    score -= (m.unwrap_count.min(30) as f64) * 1.0;
    score -= (m.expect_count.min(20) as f64) * 0.5;

    score.clamp(0.0, 100.0) as u8
}

fn calculate_performance_score(m: &RustMetrics) -> u8 {
    let mut score = 100.0;

    score -= (m.clone_count.min(50) as f64) * 0.5;

    score -= (m.loop_clone_count.min(10) as f64) * 3.0;

    score -= (m.collect_count.min(20) as f64) * 1.0;

    score -= (m.string_alloc_count.min(30) as f64) * 0.5;

    score.clamp(0.0, 100.0) as u8
}
fn calculate_maintainability_score(m: &RustMetrics) -> u8 {
    let mut score = 100.0;

    let total_types =
        m.struct_count + m.enum_count + m.trait_count;

    // 定义很多，实现很少
    if total_types > 0 {
        let ratio = m.impl_count as f64 / total_types as f64;

        if ratio < 0.5 {
            score -= 20.0;
        } else if ratio < 0.8 {
            score -= 10.0;
        }
    }

    // Rc + RefCell 往往意味着复杂共享状态
    score -= ((m.rc_count + m.refcell_count).min(10) as f64);

    score.clamp(0.0, 100.0) as u8
}
fn calculate_idiom_score(m: &RustMetrics) -> u8 {
    let mut score = 70.0;

    // 使用 trait、impl 加分
    score += (m.trait_count.min(20) as f64) * 0.5;

    score += (m.impl_count.min(20) as f64) * 0.5;

    // Arc 比 Rc 更符合并发 Rust
    score += (m.arc_count.min(10) as f64) * 1.0;

    // Rc/RefCell 扣分
    score -= ((m.rc_count + m.refcell_count).min(20) as f64) * 1.0;

    // unwrap 略微扣分
    score -= (m.unwrap_count.min(20) as f64) * 0.2;

    score.clamp(0.0, 100.0) as u8
}