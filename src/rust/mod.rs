pub mod analyzer;
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RustMetrics {
    // 类型与函数计数
    pub struct_count: usize,
    pub enum_count: usize,
    pub trait_count: usize,
    pub impl_count: usize,
    pub fn_count: usize,

    // Safety
    pub unsafe_count: usize,
    pub unwrap_count: usize,
    pub expect_count: usize,

    // Performance
    pub clone_count: usize,
    pub loop_clone_count: usize,
    pub collect_count: usize,
    pub string_alloc_count: usize,

    // Ownership/Concurrency
    pub rc_count: usize,
    pub arc_count: usize,
    pub refcell_count: usize,
    pub mutex_count: usize,

    // Project
    pub total_files: usize,
    pub total_lines: usize,
}

#[derive(Debug, Clone)]
pub struct FileMetrics {
    pub path: String,
    pub metrics: RustMetrics,
}