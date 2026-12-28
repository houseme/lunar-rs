# lunar-rs

[简体中文](README_CN.md) · [Calendar playground](https://houseme.github.io/lunar-rs/#playground) · [API reference](https://docs.rs/lunar-rs/latest/lunar_rs/) · [crates.io](https://crates.io/crates/lunar-rs)

Convert between Gregorian and Chinese lunar dates, find the **24 solar terms**,
and query festivals and public holidays in Rust. The ShouXing astronomical
algorithms and embedded tables work offline. The default build has **no
third-party runtime dependencies**.

## Convert a date

Add the release candidate to `Cargo.toml`. Import it as `lunar_rs` in Rust.

```toml
[dependencies]
lunar-rs = "1.0.0-rc1"
```

May 24, 2020 was the second day of the **leap fourth month**. Use `-4` for the leap month and `4` for the regular fourth month.

```rust
use lunar_rs::{Lunar, LunarError, Solar};

fn main() -> Result<(), LunarError> {
    let solar = Solar::from_ymd(2020, 5, 24)?;
    let lunar = solar.lunar();
    assert_eq!(lunar.to_string(), "二〇二〇年闰四月初二");
    assert_eq!(lunar.month(), -4);
    assert_eq!(lunar.year_in_gan_zhi(), "庚子");

    let back = Lunar::from_ymd(2020, -4, 2)?.solar();
    assert_eq!(back.to_ymd(), "2020-05-24");
    Ok(())
}
```

Both constructors return `Result`. A leap month that does not exist in the given year returns `LunarError::LeapMonthAbsent`. The Gregorian reform skips October 5–14, 1582, so the day after October 4 is October 15.

## Find solar terms and events

Use `JieQi` for a specific instant. To build a calendar view, filter events over a date range. Both endpoints are included.

```rust
use lunar_rs::{EventKind, EventQuery, JieQi, Solar};

let term = JieQi::from_name(2012, "白露").unwrap();
assert_eq!(term.solar().to_ymd_hms(), "2012-09-07 13:29:01");

let start = Solar::from_ymd(2021, 12, 20).unwrap();
let end = Solar::from_ymd(2021, 12, 21).unwrap();
let query = EventQuery::new().with_kind(EventKind::JieQi);
let events = start.find_events_until(end, &query);
assert_eq!(events.len(), 1);
assert_eq!(events[0].name(), "冬至");
```

Use `holiday_util::get_holiday` for public holidays and make-up workdays. The bundled schedule covers a limited set of years. Call `holiday_util::set_holidays` to replace it for the entire process and `holiday_util::reset_holidays` to restore it.

## Choose an API

| Task | Entry points |
| --- | --- |
| Move by day, month or workday | `solar.next_day(1)`, `solar.next_month(1)`, `solar.next(1, true)` |
| Start the year at Lunar New Year, the day of Li Chun or its exact instant | `lunar.year_in_gan_zhi()`, `lunar.year_in_gan_zhi_by_li_chun()`, `lunar.year_in_gan_zhi_exact()` |
| Four Pillars and fortune cycles | `lunar.eight_char()`, `eight_char.yun(Gender::Man)` |
| Buddhist and Taoist dates | `lunar.foto()`, `lunar.tao()` |
| Hijri, Japanese era and Julian dates | `solar.hijri()`, `solar.japanese()`, `solar.julian_calendar()` |

## Optional features

- **`i18n`** adds Chinese and English formatting. Enable it with `features = ["i18n"]` and call `solar.week_in_lang(Language::En)`.
- **`serde`** enables serialization and deserialization. The published `1.0.0-rc1` fails to compile with this feature. Replace the dependency above with the following Git revision containing the fix.

```toml
[dependencies]
lunar-rs = { git = "https://github.com/houseme/lunar-rs", rev = "7825c54ffd0f27ee9123d9c36ca743e1bb3a82fc", features = ["serde"] }
```

Owned values such as `Solar` can deserialize from temporary input. Types that borrow `&'static str`, including `EventDayGroup` and `PhaseDay`, require input that lives for `'static`.

## Development

```sh
cargo test --locked --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo doc --locked --all-features --no-deps --open
```

Inspired by [lunar-go](https://github.com/6tail/lunar-go) and [lunar-javascript](https://github.com/6tail/lunar-javascript).

Licensed under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
