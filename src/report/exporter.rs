use crate::metrics::HealthReport;
use anyhow::Result;

pub fn to_csv(report: &HealthReport) -> Result<String> {
    let mut wtr = csv::Writer::from_writer(vec![]);

    wtr.write_record(&["指标", "数值"])?;
    wtr.write_record(&["整体健康评分", &report.overall_score.to_string()])?;
    wtr.write_record(&["安全性评分", &report.rust_health.safety_score.to_string()])?;
    wtr.write_record(&[
        "性能评分",
        
        &report.rust_health.performance_score.to_string(),
    ])?;
    wtr.write_record(&[
        "可维护性评分",
        
        &report.rust_health.maintainability_score.to_string(),
    ])?;
    wtr.write_record(&[
        "Rust惯用法评分",
        
        &report.rust_health.idiom_score.to_string(),
    ])?;

    let data = String::from_utf8(wtr.into_inner()?)?;
    Ok(data)
}
