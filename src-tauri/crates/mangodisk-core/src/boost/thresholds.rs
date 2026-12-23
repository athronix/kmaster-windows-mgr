//! Risk thresholds shared by the desktop strip and the LAN web view.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BoostThresholdLevel {
    Green,
    Yellow,
    Red,
    Unknown,
}

/// Map a utilization percentage to a stable risk color. Values outside 0..=100
/// are rejected as unknown rather than clamped into a misleading green state.
pub fn level_for(percent: Option<f64>, yellow: f64, red: f64) -> BoostThresholdLevel {
    let Some(value) = percent else {
        return BoostThresholdLevel::Unknown;
    };
    if !value.is_finite() || !(0.0..=100.0).contains(&value) {
        return BoostThresholdLevel::Unknown;
    }
    if value >= red {
        BoostThresholdLevel::Red
    } else if value >= yellow {
        BoostThresholdLevel::Yellow
    } else {
        BoostThresholdLevel::Green
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_boundaries() {
        assert_eq!(
            level_for(Some(59.9), 60.0, 85.0),
            BoostThresholdLevel::Green
        );
        assert_eq!(
            level_for(Some(60.0), 60.0, 85.0),
            BoostThresholdLevel::Yellow
        );
        assert_eq!(
            level_for(Some(84.9), 60.0, 85.0),
            BoostThresholdLevel::Yellow
        );
        assert_eq!(level_for(Some(85.0), 60.0, 85.0), BoostThresholdLevel::Red);
    }

    #[test]
    fn unknown_or_invalid_values_are_not_green() {
        assert_eq!(level_for(None, 60.0, 85.0), BoostThresholdLevel::Unknown);
        assert_eq!(
            level_for(Some(-1.0), 60.0, 85.0),
            BoostThresholdLevel::Unknown
        );
        assert_eq!(
            level_for(Some(101.0), 60.0, 85.0),
            BoostThresholdLevel::Unknown
        );
        assert_eq!(
            level_for(Some(f64::NAN), 60.0, 85.0),
            BoostThresholdLevel::Unknown
        );
    }
}
