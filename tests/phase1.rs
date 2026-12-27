use lunar_rs::holiday_util;

#[test]
fn holiday_queries_keep_chronological_order_across_years() {
    let holidays = holiday_util::get_holidays_by_target_ymd(2002, 1, 1);
    let days: Vec<_> = holidays.iter().map(lunar_rs::Holiday::day).collect();
    assert_eq!(days, ["2001-12-29", "2001-12-30", "2002-01-01", "2002-01-02", "2002-01-03"]);
    assert!(holidays.iter().all(|holiday| holiday.target() == "2002-01-01"));
    let december = holiday_util::get_holidays("2001-12");
    assert_eq!(december.iter().map(lunar_rs::Holiday::day).collect::<Vec<_>>(), &days[..2]);
    assert!(holiday_util::get_holidays_by_target_ymd(2001, 1, 1).is_empty());
}

#[test]
fn holiday_override_api_accepts_current_snapshot() {
    let names = holiday_util::holiday_names();
    let data = holiday_util::holiday_data();

    holiday_util::set_holiday_data(data.clone()).unwrap();
    holiday_util::replace_holiday_data(data.clone()).unwrap();
    holiday_util::set_holidays(names.clone(), data.clone()).unwrap();
    holiday_util::replace_holidays(names.clone(), data.clone()).unwrap();
    holiday_util::load_holiday_data(data.clone()).unwrap();
    holiday_util::load_holidays(names.clone(), data.clone()).unwrap();

    assert_eq!(holiday_util::holiday_names(), names);
    assert_eq!(holiday_util::holiday_data(), data);

    holiday_util::reset_holidays();
}

#[test]
fn holiday_override_api_rejects_invalid_payload() {
    let names_before = holiday_util::holiday_names();
    let data_before = holiday_util::holiday_data();

    let err = holiday_util::set_holiday_data("bad-data").unwrap_err();
    assert!(err.to_string().contains("multiple"));

    let err = holiday_util::set_holidays(vec!["元旦".to_string()], "202401012020240101").unwrap_err();
    assert!(err.to_string().contains("name index"));

    let err = holiday_util::replace_holiday_data("bad-data").unwrap_err();
    assert!(err.to_string().contains("multiple"));

    let err = holiday_util::load_holidays(vec!["元旦".to_string()], "202401012020240101").unwrap_err();
    assert!(err.to_string().contains("name index"));

    assert_eq!(holiday_util::holiday_names(), names_before);
    assert_eq!(holiday_util::holiday_data(), data_before);
}
