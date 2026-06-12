use super::{FileMetrics, RustMetrics};
use anyhow::Result;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;
use syn::{parse_file, Item};

pub fn analyze_project(project_path: &str) -> Result<RustMetrics> {
    let mut total_metrics = RustMetrics::default();
    let mut _file_metrics = Vec::new();

    for entry in WalkDir::new(project_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "rs"))
    {
        let path = entry.path();
        if let Ok(metrics) = analyze_file(path) {
            total_metrics.struct_count += metrics.struct_count;
            total_metrics.enum_count += metrics.enum_count;
            total_metrics.trait_count += metrics.trait_count;
            total_metrics.impl_count += metrics.impl_count;
            total_metrics.fn_count += metrics.fn_count;
            total_metrics.unsafe_count += metrics.unsafe_count;
            total_metrics.unwrap_count += metrics.unwrap_count;
            total_metrics.expect_count += metrics.expect_count;
            total_metrics.clone_count += metrics.clone_count;
            total_metrics.loop_clone_count += metrics.loop_clone_count;
            total_metrics.collect_count += metrics.collect_count;
            total_metrics.string_alloc_count += metrics.string_alloc_count;
            total_metrics.rc_count += metrics.rc_count;
            total_metrics.arc_count += metrics.arc_count;
            total_metrics.refcell_count += metrics.refcell_count;
            total_metrics.mutex_count += metrics.mutex_count;
            total_metrics.total_files += 1;

            _file_metrics.push(FileMetrics {
                path: path.display().to_string(),
                metrics,
            });
        }
    }

    Ok(total_metrics)
}

pub fn analyze_file(file_path: &Path) -> Result<RustMetrics> {
    let content = fs::read_to_string(file_path)?;
    let mut metrics = RustMetrics::default();

    metrics.total_lines = content.lines().count();

    // AST分析
    if let Ok(ast) = parse_file(&content) {
        for item in ast.items {
            match item {
                Item::Struct(_s) => metrics.struct_count += 1,
                Item::Enum(_e) => metrics.enum_count += 1,
                Item::Trait(_t) => metrics.trait_count += 1,
                Item::Impl(_i) => metrics.impl_count += 1,
                Item::Fn(_f) => metrics.fn_count += 1,
                _ => {}
            }
        }
    }

    // 文本模式检测
    metrics.unwrap_count = content.matches(".unwrap(").count();
    metrics.expect_count = content.matches(".expect(").count();
    metrics.clone_count = content.matches(".clone(").count();
    metrics.unsafe_count = content.matches("unsafe").count();
    metrics.rc_count = content.matches("Rc<").count();
    metrics.arc_count = content.matches("Arc<").count();
    metrics.refcell_count = content.matches("RefCell<").count();
    metrics.mutex_count = content.matches("Mutex<").count();

    // 性能增强检测
    metrics.loop_clone_count = detect_loop_clones(&content);
    metrics.collect_count = content.matches(".collect(").count();
    metrics.string_alloc_count = content.matches("String::from(").count() + content.matches("format!(").count();

    Ok(metrics)
}

// 简单字符串匹配，检测循环中的 clone
fn detect_loop_clones(content: &str) -> usize {
    let mut count = 0;
    for line in content.lines() {
        if line.contains("for") && line.contains(".clone(") {
            count += 1;
        }
        if line.contains("iter().map") && line.contains(".clone(") {
            count += 1;
        }
    }
    count
}