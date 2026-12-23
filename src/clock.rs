use jiff::{Timestamp, tz::TimeZone};
use std::time::Duration;

pub fn read(now: Timestamp, zone: &str) -> (String, Duration) {
    let tz = if zone.is_empty() {
        TimeZone::system()
    } else {
        TimeZone::get(zone).unwrap_or_else(|_| TimeZone::system())
    };
    let local = now.to_zoned_datetime(tz);
    (
        format!(
            "{:02}:{:02}:{:02}",
            local.hour(),
            local.minute(),
            local.second()
        ),
        Duration::from_millis(1000 - now.subsec_millisecond().rem_euclid(1000) as u64),
    )
}

#[test]
fn dst_and_alignment() {
    let zone = "America/New_York";
    assert_eq!(
        read("2025-03-09T06:59:59.780Z".parse().unwrap(), zone),
        ("01:59:59".into(), Duration::from_millis(220))
    );
    assert_eq!(
        read("2025-03-09T07:00:00Z".parse().unwrap(), zone).0,
        "03:00:00"
    );
}
