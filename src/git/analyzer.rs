use super::{ContributorStats, GitStats};
use anyhow::{Context, Result};
use git2::Repository;
use std::collections::HashMap;

pub fn analyze_repo(repo_path: &str) -> Result<GitStats> {
    let repo =
        Repository::open(repo_path).with_context(|| format!("无法打开仓库: {}", repo_path))?;
    let mut revwalk = repo.revwalk()?;

    if let Err(e) = revwalk.push_head() {
        eprintln!("警告: 无法读取仓库 HEAD: {}", e);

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

    let mut total_commits = 0;
    let mut first_commit_date = None;
    let mut last_commit_date = None;
    let mut contributor_map: HashMap<String, ContributorStats> = HashMap::new();
    let mut commits_by_month: HashMap<String, usize> = HashMap::new();

    for oid_result in revwalk {
        let oid = oid_result?;
        let commit = repo.find_commit(oid)?;

        let author_name = commit.author().name().unwrap_or("Unknown").to_string();
        let date = chrono::DateTime::from_timestamp(commit.time().seconds(), 0)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| "Unknown".to_string());

        let month_key = date.chars().take(7).collect::<String>();
        *commits_by_month.entry(month_key).or_insert(0) += 1;

        if last_commit_date.is_none() {
            last_commit_date = Some(date.clone());
        }
        first_commit_date = Some(date);

        let stats = contributor_map
            .entry(author_name.clone())
            .or_insert_with(|| ContributorStats {
                name: author_name,
                commit_count: 0,
                lines_added: 0,
                lines_deleted: 0,
            });

        stats.commit_count += 1;

        // 统计当前提交的新增/删除行
        if commit.parent_count() > 0 {
            if let Ok(parent) = commit.parent(0) {
                if let (Ok(parent_tree), Ok(tree)) = (parent.tree(), commit.tree()) {
                    if let Ok(diff) =
                        repo.diff_tree_to_tree(Some(&parent_tree), Some(&tree), None)
                    {
                        if let Ok(diff_stats) = diff.stats() {
                            stats.lines_added += diff_stats.insertions();
                            stats.lines_deleted += diff_stats.deletions();
                        }
                    }
                }
            }
        }

        total_commits += 1;
    }

    let mut contributors: Vec<ContributorStats> = contributor_map.into_values().collect();
    contributors.sort_by(|a, b| b.commit_count.cmp(&a.commit_count));

    let mut commits_by_month: Vec<(String, usize)> = commits_by_month.into_iter().collect();
    commits_by_month.sort_by(|a, b| a.0.cmp(&b.0));

    Ok(GitStats {
        total_commits,
        total_contributors: contributors.len(),
        first_commit_date,
        last_commit_date,
        contributors,
        commits_by_month,
    })
}
