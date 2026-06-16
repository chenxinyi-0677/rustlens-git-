use std::collections::BTreeMap;
use chrono::{NaiveDateTime, Datelike};

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct ProjectEvolution {
    pub development_stage: String,
    pub avg_commits_per_week: f64,
    pub peak_month: String,
    pub activity_trend: String, // Increasing / Stable / Decreasing
}
pub fn analyze_project_evolution(commits: &[git2::Commit]) -> ProjectEvolution {
    use chrono::NaiveDateTime;

    if commits.is_empty() {
        return ProjectEvolution {
            development_stage: "No Commits".into(),
            avg_commits_per_week: 0.0,
            peak_month: "-".into(),
            activity_trend: "-".into(),
        };
    }

    let mut month_map: BTreeMap<String, usize> = BTreeMap::new();

    let mut first_time = i64::MAX;
    
    let mut last_time = i64::MIN;

    for commit in commits {
        let ts = commit.time().seconds();
        first_time = first_time.min(ts);
        
        last_time = last_time.max(ts);

        let dt = NaiveDateTime::from_timestamp_opt(ts, 0).unwrap();
        let month = format!("{}-{:02}", dt.year(), dt.month());
        *month_map.entry(month).or_insert(0) += 1;
    }

    let total_weeks = ((last_time - first_time) as f64 / (7.0 * 24.0 * 3600.0)).max(1.0);
    let total_commits: usize = month_map.values().sum();

    let avg_per_week = total_commits as f64 / total_weeks;

    // 判断开发阶段
    let development_stage = if avg_per_week > 5.0 {
        "Rapid Development"
        
    } else if avg_per_week > 1.0 {
        "Active"
        
    } else {
        "Maintenance"
    }.to_string();

    // 找最活跃月份
    let peak_month = month_map.iter()
        .max_by_key(|(_, &count)| count)
        .map(|(month, _)| month.clone())
        .unwrap_or("-".into());

    // 判断趋势：前半段 vs 后半段提交数
    let n = month_map.len();
    let first_half_sum: usize = month_map.iter().take(n/2).map(|(_, &c)| c).sum();
    let second_half_sum: usize = month_map.iter().skip(n/2).map(|(_, &c)| c).sum();

    let activity_trend = if second_half_sum > first_half_sum {
        "Increasing"
        
    } else if second_half_sum < first_half_sum {
        "Decreasing"
        
    } else {
        "Stable"
    }.to_string();

    ProjectEvolution {
        development_stage,
        avg_commits_per_week: (avg_per_week * 10.0).round() / 10.0, // 保留一位小数
        peak_month,
        activity_trend,
    }
}