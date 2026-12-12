use crate::game::{fmt_n, City};

pub const NIGHTLY: &str = "夜间收支";
pub const SHORT_TAX: &str = "商税短收";

pub struct TaxAssessment {
    base: f64,
    pub normal: f64,
    pub collected: f64,
    adjustments: Vec<(&'static str, f64)>,
}

impl TaxAssessment {
    pub fn new(base: f64) -> Self {
        Self { base, normal: base, collected: base, adjustments: Vec::new() }
    }

    pub fn adjust(&mut self, reason: &'static str, factor: f64) {
        let before = self.collected;
        self.collected *= factor;
        let change = self.collected - before;
        if change.abs() >= 0.05 { self.adjustments.push((reason, change)); }
    }

    pub fn note(&self, forecast: bool) -> String {
        let adjustments = self.adjustments.iter().map(|(name, delta)| format!("{name} {delta:+.1} 两"))
            .collect::<Vec<_>>().join("、");
        let details = if adjustments.is_empty() { String::new() } else { format!("经 {} 调整。", adjustments) };
        let (verb, timing) = if forecast { ("预计收", "以子正到账为准") } else { ("实收", "计入库银") };
        format!("商税{verb} {} 两，{timing}。基额 {} 两。{details}", fmt_n(self.collected), fmt_n(self.base))
    }

    pub fn main_loss(&self) -> Option<(&'static str, f64)> {
        self.adjustments.iter().copied().filter(|(reason, delta)| *reason != "民心与市面" && *delta < 0.0)
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
    }
}

#[derive(Clone, Copy, Default)]
pub struct Funds {
    pub silver: f64,
    pub grain: f64,
    pub reserve: f64,
}

impl Funds {
    pub fn take(city: &City, reserve: f64) -> Self {
        Self { silver: city.silver, grain: city.grain, reserve }
    }

    pub fn change(self, after: Self) -> Self {
        Self { silver: after.silver - self.silver, grain: after.grain - self.grain, reserve: after.reserve - self.reserve }
    }

    pub fn changed(self) -> bool {
        [self.silver, self.grain, self.reserve].into_iter().any(|amount| amount.abs() >= 0.5)
    }
}

#[derive(Clone, Copy)]
pub struct Posting {
    pub title: &'static str,
    pub funds: Funds,
    pub unusual: bool,
}

impl Posting {
    pub fn is_night(self) -> bool { matches!(self.title, NIGHTLY | SHORT_TAX) }
}

pub struct Entry {
    pub time: u32,
    pub posting: Posting,
    pub note: String,
    pub receipt: Option<usize>,
    pub effects: Vec<(&'static str, String)>,
}

#[derive(Default)]
pub struct Accounts {
    pub entries: Vec<Entry>,
    pub focused: Option<usize>,
    seen: usize,
}

impl Accounts {
    pub fn record(&mut self, time: u32, mut posting: Posting, note: &str, receipt: Option<usize>) {
        if posting.title == SHORT_TAX && self.entries.iter().rev().find(|entry| entry.posting.is_night())
            .is_some_and(|entry| entry.posting.title == SHORT_TAX) {
            posting.unusual = false;
        }
        if posting.funds.changed() {
            self.entries.push(Entry { time, posting, note: note.into(), receipt, effects: Vec::new() });
        }
    }

    fn latest_night_index(&self) -> Option<usize> {
        self.entries.iter().rposition(|entry| entry.posting.is_night())
    }

    pub fn latest_night(&self) -> Option<&Entry> {
        self.latest_night_index().map(|index| &self.entries[index])
    }

    pub fn note_night_effects(&mut self, time: u32, effects: Vec<(&'static str, String)>) {
        if let Some(index) = self.latest_night_index().filter(|&index| self.entries[index].time == time) {
            self.entries[index].effects = effects;
        }
    }

    pub fn focus_latest_night(&mut self) {
        self.focused = self.latest_night_index();
        self.seen = self.entries.len();
    }

    pub fn alert(&self) -> Option<&Entry> {
        self.entries[self.seen..].iter().rev().find(|entry| entry.posting.unusual)
    }

    pub fn mark_read(&mut self, from_alert: bool) {
        self.focused = if from_alert {
            self.entries[self.seen..].iter().rposition(|entry| entry.posting.unusual).map(|index| self.seen + index)
        } else { None };
        self.seen = self.entries.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_postings_reconcile_the_change_in_main_granary_and_treasury() {
        let mut city = City::new(1841);
        let before = Funds::take(&city, 0.0);
        let (messages, _) = city.settle_day();
        let posted = messages.iter().filter_map(|message| message.posting).fold(Funds::default(), |sum, item| Funds {
            silver: sum.silver + item.funds.silver,
            grain: sum.grain + item.funds.grain,
            reserve: 0.0,
        });
        let actual = before.change(Funds::take(&city, 0.0));
        assert!((posted.silver - actual.silver).abs() < 0.001);
        assert!((posted.grain - actual.grain).abs() < 0.001);
    }

    #[test]
    fn displayed_tax_breakdown_reconciles_and_identifies_largest_loss() {
        let mut city = City::new(42);
        city.day = 35;
        city.morale = 75.0;
        city.polity.market_closed = 37;
        let quote = city.tax_assessment(city.day, true, 54.0, 0.79, 0.0);
        let net = quote.adjustments.iter().map(|(_, change)| change).sum::<f64>();
        assert!((quote.base + net - quote.collected).abs() < 0.001);
        assert_eq!(quote.main_loss().unwrap().0, "粮行罢市");
        let note = quote.note(false);
        for reason in ["粮行罢市", "街市积水", "疫势波及市面", "米贵缺货"] {
            assert!(note.contains(reason), "{reason}");
        }
        assert!(quote.note(true).contains("预计收"));
    }

    #[test]
    fn nightly_detail_is_attached_to_the_right_date_and_can_be_focused() {
        let mut accounts = Accounts::default();
        let funds = Funds { silver: 50.0, grain: -307.0, reserve: 0.0 };
        accounts.record(24, Posting { title: NIGHTLY, funds, unusual: false }, "商税", None);
        accounts.record(25, Posting { title: "补仓", funds, unusual: false }, "后来", None);
        accounts.note_night_effects(24, vec![("可调夫役", "52人".into())]);
        accounts.focus_latest_night();
        assert_eq!(accounts.focused, Some(0));
        assert_eq!(accounts.latest_night().unwrap().effects[0].1, "52人");
    }

    #[test]
    fn recurring_short_tax_keeps_a_line_in_the_ledger_without_repeating_its_alert() {
        let mut accounts = Accounts::default();
        let funds = Funds { silver: 50.0, grain: -300.0, reserve: 0.0 };
        let shortfall = Posting { title: SHORT_TAX, funds, unusual: true };
        accounts.record(24, shortfall, "短收", None);
        assert!(accounts.alert().is_some());
        accounts.mark_read(true);
        assert_eq!(accounts.focused, Some(0));
        accounts.record(48, shortfall, "照旧短收", None);
        assert!(accounts.alert().is_none());
        accounts.record(72, Posting { title: NIGHTLY, funds, unusual: false }, "短收已解", None);
        accounts.record(96, shortfall, "新一轮短收", None);
        assert_eq!(accounts.alert().map(|entry| entry.time), Some(96));
        assert_eq!(accounts.entries.len(), 4);
    }

    #[test]
    fn breach_alert_records_the_amount_that_actually_left_the_granary() {
        let mut city = City::new(1841);
        city.water = 20.0;
        let before = city.grain;
        let posting = (0..256).find_map(|_| city.river_risk().into_iter().find_map(|message| message.posting))
            .expect("水势远过堤顶时会产生决口钱粮报");
        assert!(posting.unusual);
        assert!((posting.funds.grain - (city.grain - before)).abs() < 0.001);
        assert!(posting.funds.grain < 0.0);
    }
}
