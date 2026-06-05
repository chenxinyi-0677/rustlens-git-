pub mod analyzer;

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RustMetrics {
    pub struct_count: usize,
    pub enum_count: usize,
    pub trait_count: usize,
    pub impl_count: usize,
    pub fn_count: usize,
    pub unsafe_count: usize,
    pub unwrap_count: usize,
    pub expect_count: usize,
    pub clone_count: usize,
    pub rc_count: usize,
    pub arc_count: usize,
    pub refcell_count: usize,
    pub mutex_count: usize,
    pub total_files: usize,
    pub total_lines: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetrics {
    pub path: String,
    pub metrics: RustMetrics,
}