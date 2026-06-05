use super::{CommitInfo, ContributorStats, GitStats};
use anyhow::{Context, Result};
use git2::Repository;
use std::collections::HashMap;


pub fn analyze_repo(repo_path: &str) -> Result<GitStats> {
    let repo = Repository::open(repo_path)
        .with_context(|| format!("无法打开仓库: {}", repo_path))?;
    let mut revwalk = repo.revwalk()?;

    // 处理空仓库或 HEAD 损坏情况
    if let Err(e) = revwalk.push_head() {
        eprintln!("警告: 无法读取仓库 HEAD: {}", e);

        // 打印可用分支，方便调试
        if let Ok(branches) = repo.branches(None) {
            eprintln!("发现的分支:");

            for branch in branches {
                if let Ok((branch, _)) = branch {
                    if let Ok(Some(name)) = branch.name() {
                        eprintln!("  - {}", name);
                    }
                }
            }
        }

        return Ok(GitStats {
            total_commits: 0,
            total_contributors: 0,
            first_commit_date: None,
            last_commit_date: None,
            contributors: Vec::new(),
            commits_by_month: Vec::new(),
        });
    }
    let mut commits = Vec::new();
    let mut contributor_map: HashMap<String, ContributorStats> = HashMap::new();
    let mut commits_by_month: HashMap<String, usize> = HashMap::new();

    for oid_result in revwalk {
        let oid = oid_result?;
        let commit = repo.find_commit(oid)?;

        // 修复：先获取 author 字符串，然后 clone 使用
        let author_name = commit.author().name().unwrap_or("Unknown").to_string();

        let date = chrono::DateTime::from_timestamp(commit.time().seconds(), 0)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| "Unknown".to_string());

        // 按月统计 - 使用 date 的 clone
        let month_key = date.chars().take(7).collect::<String>();
        *commits_by_month.entry(month_key).or_insert(0) += 1;

        // 统计贡献者 - 使用 author_name 的 clone
        let stats = contributor_map
            .entry(author_name.clone())
            .or_insert_with(|| ContributorStats {
                name: author_name.clone(),
                commit_count: 0,
                lines_added: 0,
                lines_deleted: 0,
            });
        stats.commit_count += 1;

        commits.push(CommitInfo {
            hash: oid.to_string(),
            author: author_name,  // 现在 ownership 移动到这里
            date,
            message: commit.message().unwrap_or("").to_string(),
            files_changed: 0,
        });
    }

    let mut contributors: Vec<ContributorStats> = contributor_map.into_values().collect();
    contributors.sort_by(|a, b| b.commit_count.cmp(&a.commit_count));

    let mut commits_by_month_vec: Vec<(String, usize)> = commits_by_month.into_iter().collect();
    commits_by_month_vec.sort_by(|a, b| a.0.cmp(&b.0));

    Ok(GitStats {
        total_commits: commits.len(),
        total_contributors: contributors.len(),
        first_commit_date: commits.last().map(|c| c.date.clone()),
        last_commit_date: commits.first().map(|c| c.date.clone()),
        contributors,
        commits_by_month: commits_by_month_vec,
    })
}