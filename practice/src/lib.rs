pub trait GuildHerald {
    fn proclaim(&self, alert: &str);
}

pub struct ManaReactor<'a, T: GuildHerald> {
    herald: &'a T,
    mana: usize,
    max_mana: usize,
}

impl<'a, T> ManaReactor<'a, T>
where
    T: GuildHerald,
{
    pub fn new(herald: &'a T, max_mana: usize) -> ManaReactor<'a, T> {
        ManaReactor {
            herald,
            mana: 0,
            max_mana,
        }
    }

    pub fn channel_mana(&mut self, amount: usize) {
        self.mana = amount;
        let ratio = self.mana as f64 / self.max_mana as f64;

        if ratio >= 1.0 {
            self.herald.proclaim("CRITICAL: Mana reactor meltdown!");
        } else if ratio >= 0.75 {
            self.herald.proclaim("WARNING: Mana levels above 75%!");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct MockHerald {
        recorded_alerts: RefCell<Vec<String>>,
    }

    impl MockHerald {
        fn new() -> MockHerald {
            MockHerald {
                recorded_alerts: RefCell::new(vec![]),
            }
        }
    }

    impl GuildHerald for MockHerald {
        fn proclaim(&self, alert: &str) {
            // Writer: dynamically locks RefCell for this single line, then unlocks at `;`
            self.recorded_alerts.borrow_mut().push(String::from(alert));
        }
    }

    #[test]
    fn warns_when_mana_exceeds_75_percent() {
        let mock_herald = MockHerald::new();
        let mut reactor = ManaReactor::new(&mock_herald, 100);

        reactor.channel_mana(80);

        assert_eq!(mock_herald.recorded_alerts.borrow().len(), 1);
    }
}
