use crate::game::City;

pub const NIGHTLY: &str = "夜间收支";
pub const SHORT_TAX: &str = "商税短收";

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
            self.entries.push(Entry { time, posting, note: note.into(), receipt });
        }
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
