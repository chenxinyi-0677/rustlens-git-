pub mod health;
pub mod trend;

use serde::{Deserialize, Serialize};
use crate::metrics::trend::TrendPrediction;
use crate::git::change_impact::ChangeImpact;
use crate::git::evolution::ProjectEvolution;
//use crate::git::GitStats;
//use crate::rust::RustMetrics;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    pub overall_score: u8,
    pub rust_health: RustHealth,
    pub change_impact: ChangeImpact,

    pub code_smells: Vec<CodeSmell>,
    pub trend_prediction: TrendPrediction,
    pub recommendations: Vec<String>,
    pub project_evolution: ProjectEvolution,
    // 新增
    pub git_stats: crate::git::GitStats,
    pub rust_metrics: crate::rust::RustMetrics,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustHealth {
    pub safety_score: u8,
    pub performance_score: u8,
    pub maintainability_score: u8,
    pub idiom_score: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeSmell {
    pub severity: Severity,
    pub file: String,
    pub line: Option<usize>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}
