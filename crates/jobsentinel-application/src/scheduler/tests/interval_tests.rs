//! Covers how the Auto-Search settings map to the scheduler's interval and enabled flag.

use super::*;

#[test]
fn test_schedule_config_follows_auto_refresh_settings() {
    for (minutes, enabled) in [(1, true), (30, false), (1440, true)] {
        let mut config = create_test_config();
        config.auto_refresh.interval_minutes = minutes;
        config.auto_refresh.enabled = enabled;
        let schedule_config = ScheduleConfig::from(&config);

        assert_eq!(schedule_config.interval_minutes, u64::from(minutes));
        assert_eq!(schedule_config.enabled, enabled);
    }
}
