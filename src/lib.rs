pub mod git;
pub mod metrics;
pub mod report;
pub mod rust;
pub mod ui;

use anyhow::Result;

pub struct RustLens {
    repo_path: String,
}

impl RustLens {
    pub fn new(repo_path: String) -> Self {
        Self { repo_path }
    }

    pub fn analyze(&self) -> Result<metrics::HealthReport> {
        // 1. Git 分析
        let git_stats = git::analyzer::analyze_repo(&self.repo_path)?;

        // 2. Rust 代码分析
        let rust_stats = rust::analyzer::analyze_project(&self.repo_path)?;

        // 3. 综合评估
        let report = metrics::health::generate_report(&git_stats, &rust_stats,&self.repo_path,);

        Ok(report)
    }
}
