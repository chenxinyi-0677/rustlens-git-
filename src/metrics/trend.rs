use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendPrediction {
    pub current_score: i32,
    pub predicted_7_days: i32,
    pub predicted_30_days: i32,
    pub slope: f64,
    pub risk_level: String,
}

pub fn predict(scores: &[i32]) -> TrendPrediction {
    if scores.is_empty() {
        return TrendPrediction {
            current_score: 0,
            predicted_7_days: 0,
            predicted_30_days: 0,
            slope: 0.0,
            risk_level: "Unknown".to_string(),
        };
    }

    if scores.len() == 1 {
        let score = scores[0];

        return TrendPrediction {
            current_score: score,
            predicted_7_days: score,
            predicted_30_days: score,
            slope: 0.0,
            risk_level: classify(score),
        };
    }

    let n = scores.len() as f64;

    let x_mean = (0..scores.len())
        .map(|x| x as f64)
        .sum::<f64>()
        / n;

    let y_mean = scores
        .iter()
        .map(|s| *s as f64)
        .sum::<f64>()
        / n;

    let numerator: f64 = scores
        .iter()
        .enumerate()
        .map(|(i, y)| {
            let dx = i as f64 - x_mean;
            let dy = *y as f64 - y_mean;
            dx * dy
        })
        .sum();

    let denominator: f64 = (0..scores.len())
        .map(|i| {
            let dx = i as f64 - x_mean;
            dx * dx
        })
        .sum();

    let slope = if denominator == 0.0 {
        0.0
    } else {
        numerator / denominator
    };

    let current = *scores.last().unwrap();

    let predicted_7_days =
        (current as f64 + slope * 7.0)
            .round()
            .clamp(0.0, 100.0) as i32;

    let predicted_30_days =
        (current as f64 + slope * 30.0)
            .round()
            .clamp(0.0, 100.0) as i32;

    TrendPrediction {
        current_score: current,
        predicted_7_days,
        predicted_30_days,
        slope,
        risk_level: classify(predicted_30_days),
    }
}

fn classify(score: i32) -> String {
    match score {
        85..=100 => "Low".to_string(),
        70..=84 => "Medium".to_string(),
        50..=69 => "High".to_string(),
        _ => "Critical".to_string(),
    }
}
