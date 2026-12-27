//! 法定节假日工具（自 2001-12-29 起）。对应 lunar-go `HolidayUtil/HolidayUtil.go`。

use std::borrow::Cow;
use std::sync::{LazyLock, RwLock};

use crate::LunarError;
use crate::holiday::Holiday;

include!("holiday_data.rs");

const SIZE: usize = 18;

// 原始记录中的名称索引必须和同一次更新的名称表一起读取。
struct HolidayData {
    names: Vec<String>,
    raw: String,
}

impl HolidayData {
    fn built_in() -> Self {
        Self { names: NAMES.iter().map(|name| (*name).to_string()).collect(), raw: RAW_DATA.to_string() }
    }
}

static HOLIDAYS: LazyLock<RwLock<HolidayData>> = LazyLock::new(|| RwLock::new(HolidayData::built_in()));

fn validate_holiday_data(data: &str, names_len: usize) -> Result<(), LunarError> {
    if names_len > 10 {
        return Err(LunarError::Parse("holiday names exceed one-digit encoding capacity".to_string()));
    }
    if !data.len().is_multiple_of(SIZE) {
        return Err(LunarError::Parse(format!("holiday raw data length {} is not a multiple of {SIZE}", data.len())));
    }
    for (chunk_index, chunk) in data.as_bytes().chunks(SIZE).enumerate() {
        if !chunk[0..8].iter().all(u8::is_ascii_digit) || !chunk[10..SIZE].iter().all(u8::is_ascii_digit) {
            return Err(LunarError::Parse(format!(
                "holiday raw data chunk {chunk_index} contains non-digit date fields"
            )));
        }
        if !chunk[8].is_ascii_digit() {
            return Err(LunarError::Parse(format!("holiday raw data chunk {chunk_index} has invalid name index")));
        }
        let name_index = usize::from(chunk[8] - b'0');
        if name_index >= names_len {
            return Err(LunarError::Parse(format!(
                "holiday raw data chunk {chunk_index} references missing holiday name index {name_index}"
            )));
        }
        if !matches!(chunk[9], b'0' | b'1') {
            return Err(LunarError::Parse(format!("holiday raw data chunk {chunk_index} has invalid work flag")));
        }
    }
    Ok(())
}

/// 当前节假日名称表快照。
pub fn holiday_names() -> Vec<String> {
    HOLIDAYS.read().unwrap().names.clone()
}

/// 当前节假日原始数据快照。
pub fn holiday_data() -> String {
    HOLIDAYS.read().unwrap().raw.clone()
}

/// 重置为内置节假日数据。
pub fn reset_holidays() {
    *HOLIDAYS.write().unwrap() = HolidayData::built_in();
    crate::event::clear_event_index_cache();
}

/// 替换完整节假日名称表与原始数据。
pub fn set_holidays(names: Vec<String>, raw_data: impl Into<String>) -> Result<(), LunarError> {
    let raw_data = raw_data.into();
    validate_holiday_data(&raw_data, names.len())?;
    *HOLIDAYS.write().unwrap() = HolidayData { names, raw: raw_data };
    crate::event::clear_event_index_cache();
    Ok(())
}

/// `set_holidays(...)` 的语义化别名。
pub fn replace_holidays(names: Vec<String>, raw_data: impl Into<String>) -> Result<(), LunarError> {
    set_holidays(names, raw_data)
}

/// 仅替换原始节假日数据，保留当前名称表。
pub fn set_holiday_data(raw_data: impl Into<String>) -> Result<(), LunarError> {
    let raw_data = raw_data.into();
    {
        let mut holidays = HOLIDAYS.write().unwrap();
        validate_holiday_data(&raw_data, holidays.names.len())?;
        holidays.raw = raw_data;
    }
    crate::event::clear_event_index_cache();
    Ok(())
}

/// `set_holiday_data(...)` 的语义化别名。
pub fn replace_holiday_data(raw_data: impl Into<String>) -> Result<(), LunarError> {
    set_holiday_data(raw_data)
}

/// 兼容“load”命名的完整节假日快照加载入口。
pub fn load_holidays(names: Vec<String>, raw_data: impl Into<String>) -> Result<(), LunarError> {
    set_holidays(names, raw_data)
}

/// 兼容“load”命名的原始节假日数据加载入口。
pub fn load_holiday_data(raw_data: impl Into<String>) -> Result<(), LunarError> {
    set_holiday_data(raw_data)
}

fn build_holiday(s: &str, names: &[String]) -> Holiday {
    let day = &s[0..8];
    let name = &names[(s.as_bytes()[8] - b'0') as usize];
    let work = s.as_bytes()[9] == b'0';
    let target = &s[10..SIZE];
    Holiday::new(day, name, work, target)
}

fn find_forward(key: &str, data: &str) -> Option<usize> {
    let start = data.find(key)?;
    let n = (data.len() - start) % SIZE;
    let mut pos = start + n;
    while pos + SIZE <= data.len() {
        if data[pos..].starts_with(key) {
            return Some(pos);
        }
        pos += SIZE;
    }
    None
}

fn find_backward(key: &str, data: &str) -> Option<usize> {
    let start = data.rfind(key)?;
    let mut end = start + key.len();
    let n = end % SIZE;
    end -= n;
    while end >= SIZE {
        if data[..end].ends_with(key) {
            return Some(end - SIZE);
        }
        end -= SIZE;
    }
    None
}

/// 按阳历日期（YYYY-MM-DD 或 YYYYMMDD）查找首个节假日。
pub fn get_holiday(ymd: &str) -> Option<Holiday> {
    let key = compact_key(ymd);
    let holidays = HOLIDAYS.read().unwrap();
    let pos = find_forward(&key, &holidays.raw)?;
    Some(build_holiday(&holidays.raw[pos..pos + SIZE], &holidays.names))
}

/// 按年月日查找首个节假日。
pub fn get_holiday_by_ymd(year: i32, month: i32, day: i32) -> Option<Holiday> {
    get_holiday(&format!("{year:04}{month:02}{day:02}"))
}

/// 按年月日查找全部节假日。
pub fn get_holidays_by_ymd(year: i32, month: i32, day: i32) -> Vec<Holiday> {
    collect_forward(&format!("{year:04}{month:02}{day:02}"))
}

/// 按年月查找全部节假日。
pub fn get_holidays_by_ym(year: i32, month: i32) -> Vec<Holiday> {
    collect_forward(&format!("{year:04}{month:02}"))
}

/// 按年查找全部节假日。
pub fn get_holidays_by_year(year: i32) -> Vec<Holiday> {
    collect_forward(&format!("{year:04}"))
}

/// 按日期查找全部节假日。
pub fn get_holidays(ymd: &str) -> Vec<Holiday> {
    collect_forward(ymd)
}

fn collect_forward(key: &str) -> Vec<Holiday> {
    let key = compact_key(key);
    let holidays = HOLIDAYS.read().unwrap();
    let Some(start) = find_forward(&key, &holidays.raw) else {
        return Vec::new();
    };
    (start..holidays.raw.len())
        .step_by(SIZE)
        .map(|pos| &holidays.raw[pos..pos + SIZE])
        .take_while(|record| record.starts_with(key.as_ref()))
        .map(|record| build_holiday(record, &holidays.names))
        .collect()
}

/// 按目标节日日期反查全部节假日（调休映射）。
pub fn get_holidays_by_target_ymd(year: i32, month: i32, day: i32) -> Vec<Holiday> {
    let key = format!("{year:04}{month:02}{day:02}");
    let holidays = HOLIDAYS.read().unwrap();
    let Some(mut pos) = find_backward(&key, &holidays.raw) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    loop {
        let record = &holidays.raw[pos..pos + SIZE];
        if !record.ends_with(&key) {
            break;
        }
        out.push(build_holiday(record, &holidays.names));
        if pos < SIZE {
            break;
        }
        pos -= SIZE;
    }
    drop(holidays);
    out.reverse();
    out
}

fn compact_key(ymd: &str) -> Cow<'_, str> {
    if ymd.contains('-') { Cow::Owned(ymd.replace('-', "")) } else { Cow::Borrowed(ymd) }
}
