use std::sync::Barrier;
use std::thread;

use lunar_rs::holiday_util::{get_holiday, reset_holidays, set_holidays};

// Keep this test in its own integration binary because the overrides are process-wide.
#[test]
fn holiday_lookup_uses_the_names_from_the_same_update() {
    let first = || set_holidays(vec!["A".into()], "202401010120240101").unwrap();
    let second = || set_holidays(vec!["unused".into(), "B".into()], "202401011020240102").unwrap();
    first();
    let start = Barrier::new(2);
    thread::scope(|scope| {
        scope.spawn(|| {
            start.wait();
            for _ in 0..500 {
                second();
                first();
            }
        });
        start.wait();
        for _ in 0..1000 {
            let holiday = get_holiday("2024-01-01").unwrap();
            assert!(matches!(
                (holiday.name(), holiday.is_work(), holiday.target()),
                ("A", false, "2024-01-01") | ("B", true, "2024-01-02")
            ));
        }
    });
    reset_holidays();
}
