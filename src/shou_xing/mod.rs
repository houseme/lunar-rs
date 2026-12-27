//! 寿星天文历（ShouXing）—— 高精度天文算法引擎。
//!
//! 基于 VSOP87（太阳黄经）与 ELP（月亮黄经）截断级数、IAU 章动模型、
//! 分段 ΔT 拟合，提供节气（太阳黄经 = k·15°）与合朔（日月黄经差 = 0）
//! 的儒略日求解。所有计算精度到秒级，是农历月大小、闰月、节气时刻的根基。
//!
//! 详见 `engine.rs` 与 `data.rs`。

mod data;
mod engine;

pub use engine::{J2000, calc_qi, calc_shuo, moon_phase_julian_day, qi_accurate_2};

/// 估算该年节气序列的起点（上一个冬至），单位为相对 J2000 的天数。
pub fn winter_solstice_estimate(year: i32) -> f64 {
    // 先计算整年跨度，保留取整前乘法和加法各自的舍入。
    let elapsed_days = f64::from(year - 2000) * 365.2422;
    let jd = (elapsed_days + 180.0).floor();
    let w = ((jd - 355.0 + 183.0) / 365.2422).floor().mul_add(365.2422, 355.0);
    if calc_qi(w) > jd { w - 365.2422 } else { w }
}
