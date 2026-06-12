#[cfg(test)]
mod tests {
    use rustlens::RustLens;

    #[test]
    fn test_analyze_self() {
        // 分析自身项目
        let lens = RustLens::new(".".to_string());
        let report = lens.analyze().unwrap();

        assert!(report.overall_score <= 100);
        assert!(!report.recommendations.is_empty());
    }

    #[test]
    fn test_code_smell_detection() {
        let lens = RustLens::new("tests/fixtures/sample_project".to_string());
        let report = lens.analyze().unwrap();

        let has_unwrap = report
            .code_smells
            .iter()
            .any(|s| s.message.contains("unwrap"));

        // sample_project 中应该检测到 unwrap
        assert!(has_unwrap);
    }
}
