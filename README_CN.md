# lunar-rs

[English](README.md) · [在线体验](https://houseme.github.io/lunar-rs/#playground) · [API 文档](https://docs.rs/lunar-rs/latest/lunar_rs/) · [crates.io](https://crates.io/crates/lunar-rs)

用 Rust 实现**公历与农历互转**、**二十四节气时刻查询**，以及节日、法定假日和调休查询。
基于寿星天文历和内置数据表，默认构建**无第三方运行时依赖**，可离线使用。

## 公历与农历互转

在 `Cargo.toml` 中添加候选版本。Rust 代码中的库名为 `lunar_rs`。

```toml
[dependencies]
lunar-rs = "1.0.0-rc1"
```

2020 年 5 月 24 日是**闰四月初二**。农历月份用负数表示闰月，`-4` 是闰四月，`4` 是普通四月。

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

两个构造函数都返回 `Result`。指定的闰月在当年不存在时，返回 `LunarError::LeapMonthAbsent`。公历改革跳过了 1582 年 10 月 5 日至 14 日，因此 10 月 4 日的下一天是 10 月 15 日。

## 查询节气和事件

查单个节气的具体时刻用 `JieQi`。制作日历视图时，可以按类型筛选一段日期内的事件，起止日期均包含在内。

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

用 `holiday_util::get_holiday` 查询法定假日和调休工作日。内置排班只覆盖部分年份。可用 `holiday_util::set_holidays` 替换整个进程的假日数据，用 `holiday_util::reset_holidays` 恢复内置数据。

## 常用接口

| 用途 | 接口 |
| --- | --- |
| 按天、月或工作日推算 | `solar.next_day(1)`, `solar.next_month(1)`, `solar.next(1, true)` |
| 按正月初一、立春日或立春时刻换年 | `lunar.year_in_gan_zhi()`, `lunar.year_in_gan_zhi_by_li_chun()`, `lunar.year_in_gan_zhi_exact()` |
| 八字与大运 | `lunar.eight_char()`, `eight_char.yun(Gender::Man)` |
| 佛历与道历 | `lunar.foto()`, `lunar.tao()` |
| 回历、日本年号历与儒略历 | `solar.hijri()`, `solar.japanese()`, `solar.julian_calendar()` |

## 可选功能

- **`i18n`** 提供中英文格式化。启用 `features = ["i18n"]` 后，可用 `solar.week_in_lang(Language::En)` 获取英文星期缩写。
- **`serde`** 支持序列化与反序列化。crates.io 上的 `1.0.0-rc1` 启用此功能后无法编译。需要此功能时，请将上面的依赖替换为已修复的 Git 版本。

```toml
[dependencies]
lunar-rs = { git = "https://github.com/houseme/lunar-rs", rev = "7825c54ffd0f27ee9123d9c36ca743e1bb3a82fc", features = ["serde"] }
```

像 `Solar` 这样拥有自身数据的类型可以从临时字符串反序列化。`EventDayGroup`、`PhaseDay` 等借用 `&'static str` 的类型要求输入数据具有 `'static` 生命周期。

## 本地验证

```sh
cargo test --locked --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo doc --locked --all-features --no-deps --open
```

参考项目 [lunar-go](https://github.com/6tail/lunar-go) 和 [lunar-javascript](https://github.com/6tail/lunar-javascript)。

可任选 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 许可证。
