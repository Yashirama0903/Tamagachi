//! Local, shared display preferences. Quiet play adjusts the pace while
//! reduced motion removes automatic travel and skips the alarm climb.
use crate::save::{path, run};
#[derive(Default, Copy, Clone)]
pub(super) struct Settings(u8);
impl Settings {
    pub fn load() -> Self {
        Self(
            path()
                .and_then(|p| {
                    run::<1>(&p, "SELECT flags FROM preferences WHERE id=1")
                        .ok()
                        .flatten()
                })
                .map_or(0, |a| a[0] as u8),
        )
    }
    pub fn quiet(self) -> bool {
        self.0 & 1 != 0
    }
    pub fn reduced(self) -> bool {
        self.0 & 2 != 0
    }
    pub fn opaque(self) -> bool {
        self.0 & 4 != 0
    }
    pub fn ledges(self) -> bool {
        self.0 & 8 != 0 && !self.reduced()
    }
    pub fn enabled(self, id: u32) -> bool {
        self.0 & (1 << (id - 90)) != 0
    }
    pub fn toggle(&mut self, id: u32) -> bool {
        self.0 ^= 1 << (id - 90);
        path().is_some_and(|db| {
            run::<1>(
                &db,
                &format!("INSERT OR REPLACE INTO preferences VALUES(1,{})", self.0),
            )
            .is_ok()
        })
    }
}
#[test]
fn settings_survive_reopening_and_reduce_overrides_jumps() {
    let mut prefs = Settings::default();
    for id in [90, 92, 93] {
        assert!(prefs.toggle(id))
    }
    let mut prefs = Settings::load();
    assert!(prefs.opaque() && prefs.quiet() && prefs.ledges());
    assert!(prefs.toggle(91));
    assert!(!prefs.ledges());
    std::fs::remove_file(path().unwrap()).unwrap();
}
