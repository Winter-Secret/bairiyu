//! 史料索引：县志、荒政书与奏档里的六十八则记录。
//!
//! 数据取自《史料索引》表，每条保留原文锚词与作者自己划定的证据边界，
//! 游戏只把可以核对的行动写进案卷，不替史料补上它没有的因果。

static RAW: &str = include_str!("../assets/archives/records.tsv");

#[derive(Clone, Copy)]
pub struct Record {
    pub id: &'static str,
    pub year: &'static str,
    pub place: &'static str,
    pub era: &'static str,
    pub actor: &'static str,
    pub other: &'static str,
    pub kind: &'static str,
    pub action: &'static str,
    pub response: &'static str,
    pub boundary: &'static str,
    pub anchor: &'static str,
    pub locator: &'static str,
    pub code: &'static str,
}

impl Record {
    /// 同时保留公历年、史料纪年和地点，缺载字段省略。
    pub fn when(&self) -> String {
        [self.year, self.era, self.place].into_iter()
            .filter(|field| !field.is_empty()).collect::<Vec<_>>().join(" · ")
    }
}

fn parse(line: &'static str) -> Option<Record> {
    let mut parts = line.split('|');
    let mut next = || parts.next().map(str::trim).unwrap_or_default();
    let record = Record {
        id: next(), year: next(), place: next(), era: next(),
        actor: next(), other: next(), kind: next(),
        action: next(), response: next(), boundary: next(),
        anchor: next(), locator: next(), code: next(),
    };
    parts.next().is_none().then_some(record)
}

pub fn all() -> Vec<Record> {
    RAW.lines()
        .filter(|line| line.starts_with("R0"))
        .filter_map(parse)
        .collect()
}

/// 案卷出处行里写到的编号：`R011、R046。卷八…` 取回两条记录。
pub fn cited_in(source: &str) -> Vec<Record> {
    let records = all();
    let mut found = Vec::new();
    for id in source.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| word.len() == 4 && word.starts_with('R')) {
        if let Some(record) = records.iter().find(|record| record.id == id) {
            if !found.iter().any(|seen: &Record| seen.id == record.id) {
                found.push(*record);
            }
        }
    }
    found
}

