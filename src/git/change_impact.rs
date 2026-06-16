use git2::{Repository, DiffOptions, DiffFormat};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChange {
    pub file: String,
    pub changes: usize,
    pub additions: usize,
    pub deletions: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeImpact {
    pub hot_files: Vec<FileChange>,
    pub hot_modules: Vec<String>,
    pub stable_modules: Vec<String>,
    pub module_heatmap: Vec<ModuleHeat>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleHeat {
    pub module: String,
    pub score: usize,
}

pub fn analyze_change_impact(repo_path: &str) -> ChangeImpact {
    let repo = Repository::open(repo_path).unwrap();

    let mut file_map: HashMap<String, FileChange> = HashMap::new();

    let mut revwalk = repo.revwalk().unwrap();
    revwalk.push_head().unwrap();

    for oid in revwalk.flatten() {
        let commit = match repo.find_commit(oid) {
            Ok(c) => c,
            Err(_) => continue,
        };

        if commit.parent_count() == 0 {
            continue;
        }

        let parent = match commit.parent(0) {
            Ok(p) => p,
            Err(_) => continue,
        };

        let old_tree = match parent.tree() {
            Ok(t) => t,
            Err(_) => continue,
        };

        let new_tree = match commit.tree() {
            Ok(t) => t,
            Err(_) => continue,
        };

        let diff = match repo.diff_tree_to_tree(
            Some(&old_tree),
            Some(&new_tree),
            None,
        ) {
            Ok(d) => d,
            Err(_) => continue,
        };

        // ===============================
        // ✔ 1. 修改次数（按文件 delta）
        // ===============================
        for delta in diff.deltas() {
            let file = match delta.new_file().path() {
                Some(p) => p.to_string_lossy().to_string(),
                None => continue,
            };

            let entry = file_map.entry(file.clone()).or_insert(FileChange {
                file: file.clone(),
                changes: 0,
                additions: 0,
                deletions: 0,
            });

            entry.changes += 1;
        }

        // ===============================
        // ✔ 2. 精确增删行（关键修复）
        // ===============================
        let mut file_line_map: HashMap<String, (usize, usize)> = HashMap::new();

        diff.print(DiffFormat::Patch, |delta, _hunk, line| {
            let file = delta.new_file().path()
                .map(|p| p.to_string_lossy().to_string());

            if let Some(file) = file {
                let entry = file_line_map.entry(file).or_insert((0, 0));

                match line.origin() {
                    '+' => entry.0 += 1,
                    '-' => entry.1 += 1,
                    _ => {}
                }
            }

            true


        }).ok();

        // ===============================
        // ✔ 3. 回写统计结果
        // ===============================
        for (file, (add, del)) in file_line_map {
            if let Some(entry) = file_map.get_mut(&file) {
                entry.additions += add;
                entry.deletions += del;
            }
        }
    }


    // ===============================
    // ✔ 4. 排序 hot files
    // ===============================
    let mut files: Vec<FileChange> = file_map.into_values().collect();

    files.sort_by(|a, b| b.changes.cmp(&a.changes));

    let hot_files = files.iter().take(5).cloned().collect();

    // ===============================
    // ✔ 5. 模块分析
    // ===============================
    let mut module_map: HashMap<String, usize> = HashMap::new();

    for f in &files {
        let module = f.file.split('/').next().unwrap_or("root");
        *module_map.entry(module.to_string()).or_insert(0) += f.changes;
    }

    let mut modules: Vec<(String, usize)> = module_map.into_iter().collect();
    modules.sort_by(|a, b| b.1.cmp(&a.1));

    let hot_modules = modules.iter()
        .take(3)
        .map(|(m, _)| m.clone())
        .collect();

    let stable_modules = modules.iter()
        .rev()
        .take(3)
        .map(|(m, _)| m.clone())
        .collect();

    let mut module_map: HashMap<String, usize> = HashMap::new();

    for f in &files {
        let module = f.file.split('/').next().unwrap_or("root");
        *module_map.entry(module.to_string()).or_insert(0) += f.changes;
    }

    let mut module_heatmap: Vec<ModuleHeat> = module_map
        .into_iter()
        .map(|(module, score)| ModuleHeat { module, score })
        .collect();

    module_heatmap.sort_by(|a, b| b.score.cmp(&a.score));
    ChangeImpact {
        hot_files,
        hot_modules,
        stable_modules,
        module_heatmap
    }
}