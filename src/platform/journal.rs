//! Pair memories belong to a household. Only a completed invitation counts.
use super::*;
use crate::{
    genome::{Axis, GeneRepository, Genome},
    save::{path, run},
};
use std::path::Path;
#[derive(Clone, Copy, Default)]
struct Tie {
    score: u8,
    activity: usize,
    stamp: u64,
}
thread_local! {
    static BOOK:Cell<[[Tie;6];6]>=Cell::default();
    static GENES:Cell<Option<[Genome;6]>>=const{Cell::new(None)};
    static REASONS:Cell<[&'static str;6]>=const{Cell::new(["Getting settled";6])};
}
pub(super) fn remember(k: Species, reason: &'static str) {
    REASONS.with(|cell| {
        let mut a = cell.get();
        a[k as usize] = reason;
        cell.set(a)
    });
}
pub(super) fn reason(k: Species) -> &'static str {
    REASONS.with(Cell::get)[k as usize]
}
pub(super) fn seed(k: Species, household: u32) -> u32 {
    GENES
        .with(Cell::get)
        .map_or(household, |all| all[k as usize].seed)
}
pub(super) fn genes(k: Species, seed: u32) -> Genome {
    GENES
        .with(Cell::get)
        .filter(|a| a[k as usize].seed == seed)
        .map(|a| a[k as usize])
        .unwrap_or_else(|| Genome::founder(k, seed, [0; 16]))
}
pub(super) fn load(db: &Path, seed: u32) -> Result<(), ()> {
    let genomes = db.founders(seed)?;
    let mut ties = [[Tie::default(); 6]; 6];
    for a in 0..6 {
        for b in a + 1..6 {
            if let Some([score, activity, stamp]) = run::<3>(
                db,
                &format!("SELECT score,activity,stamp FROM ties WHERE a={a} AND b={b}"),
            )? {
                let t = Tie {
                    score: score.min(100) as u8,
                    activity: activity.min(4) as usize,
                    stamp,
                };
                ties[a][b] = t;
                ties[b][a] = t;
            }
        }
    }
    BOOK.with(|v| v.set(ties));
    GENES.with(|v| v.set(Some(genomes)));
    Ok(())
}
fn tie(a: Species, b: Species) -> Tie {
    BOOK.with(Cell::get)[a as usize][b as usize]
}
pub(super) fn score(a: Species, b: Species) -> u8 {
    tie(a, b).score
}
pub(super) fn complete(pair: [Species; 2], activity: usize) -> Result<(), ()> {
    let [x, y] = pair;
    let (a, b) = ((x as usize).min(y as usize), (x as usize).max(y as usize));
    let score = (score(x, y) + 1).min(100);
    let stamp = now();
    run::<1>(
        &path().ok_or(())?,
        &format!("INSERT OR REPLACE INTO ties VALUES({a},{b},{score},{activity},{stamp})"),
    )?;
    let t = Tie {
        score,
        activity,
        stamp,
    };
    BOOK.with(|v| {
        let mut book = v.get();
        book[a][b] = t;
        book[b][a] = t;
        v.set(book)
    });
    let what = [
        "Just finished a chase",
        "Shared a high five",
        "Enjoyed a cuddle",
        "Napped with a friend",
        "Played copycat",
    ][activity];
    for k in pair {
        remember(k, what)
    }
    Ok(())
}
pub(super) fn summary(p: Profile, k: Species) -> String {
    let g = genes(k, seed(k, p.seed));
    let (favorite, dislike) = g.treats();
    let mut out = format!(
        "{}   ·   {}
{}

Curiosity {}   ·   Affection {}   ·   Boldness {}
Rest {}   ·   Appetite {}   ·   Mischief {}   ·   Focus {}

Favorite snack   {}
Least favorite   {}

Playmates
",
        names::label(k),
        k.label(),
        reason(k),
        g.weight(Axis::Curiosity),
        g.weight(Axis::Affection),
        g.weight(Axis::Boldness),
        g.weight(Axis::Rest),
        g.weight(Axis::Appetite),
        g.weight(Axis::Mischief),
        g.weight(Axis::Focus),
        favorite,
        dislike
    );
    let mut count = 0;
    for friend in Species::ALL {
        if friend != k && p.allowed(friend) {
            let t = tie(k, friend);
            count += 1;
            let stage = match t.score {
                0 => "Just met",
                1..=4 => "Acquaintances",
                5..=19 => "Friends",
                _ => "Best friends",
            };
            out.push_str(&format!(
                "{}   ·   {}   ·   {}/100",
                names::label(friend),
                stage,
                t.score
            ));
            if t.score > 0 {
                out.push_str(&format!(
                    "   ·   {} ({}m ago)",
                    ["Chase", "High five", "Cuddle", "Nap", "Copycat"][t.activity],
                    now().saturating_sub(t.stamp) / 60
                ));
            }
            out.push('\n');
        }
    }
    if count == 0 {
        out.push_str("Unlock friends in Pets and quests.")
    }
    out
}
#[test]
fn relationships_survive_reopening_and_ignore_order() {
    let db = path().unwrap();
    load(&db, 4).unwrap();
    let (a, b) = (Species::Dragon, Species::Dog);
    complete([a, b], 1).unwrap();
    complete([b, a], 0).unwrap();
    load(&db, 4).unwrap();
    assert_eq!(score(a, b), 2);
    assert_eq!(score(b, a), 2);
    assert_eq!(
        run::<1>(&db, "SELECT count(*) FROM ties").unwrap(),
        Some([1])
    );
    std::fs::remove_file(db).unwrap();
}
