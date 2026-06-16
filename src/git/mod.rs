pub mod analyzer;
pub mod evolution;
pub mod change_impact;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitInfo {
    pub hash: String,
    pub author: String,
    pub date: String,
    pub message: String,
    pub files_changed: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContributorStats {
    pub name: String,
    pub commit_count: usize,
    pub lines_added: usize,
    pub lines_deleted: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitStats {
    pub total_commits: usize,
    pub total_contributors: usize,
    pub first_commit_date: Option<String>,
    pub last_commit_date: Option<String>,
    pub contributors: Vec<ContributorStats>,
    pub commits_by_month: Vec<(String, usize)>,
}
