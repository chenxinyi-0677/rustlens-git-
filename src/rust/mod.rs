pub mod analyzer;

use std::ops::AddAssign;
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

impl AddAssign<&RustMetrics> for RustMetrics {
    fn add_assign(&mut self, rhs: &RustMetrics) {
        self.struct_count += rhs.struct_count;
        self.enum_count += rhs.enum_count;
        self.trait_count += rhs.trait_count;
        self.impl_count += rhs.impl_count;
        self.fn_count += rhs.fn_count;
        self.unsafe_count += rhs.unsafe_count;
        self.unwrap_count += rhs.unwrap_count;
        self.expect_count += rhs.expect_count;
        self.clone_count += rhs.clone_count;
        self.loop_clone_count += rhs.loop_clone_count;
        self.collect_count += rhs.collect_count;
        self.string_alloc_count += rhs.string_alloc_count;
        self.rc_count += rhs.rc_count;
        self.arc_count += rhs.arc_count;
        self.refcell_count += rhs.refcell_count;
        self.mutex_count += rhs.mutex_count;
        self.total_files += rhs.total_files;
        self.total_lines += rhs.total_lines;
    }
}

#[derive(Debug, Clone)]
pub struct FileMetrics {
    pub path: String,
    pub metrics: RustMetrics,
}
