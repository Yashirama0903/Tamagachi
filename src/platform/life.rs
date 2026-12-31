//! Loss requires two explicit acknowledgements. No unseen prompt can
//! advance a deadline. Archives and new identities commit atomically.
use super::*;
use crate::save::{access, path, run};
use std::path::Path;
const DAY: u64 = 86400;
const FINAL: u64 = 6 * 3600;
#[derive(Debug, PartialEq)]
enum Stage {
    Safe,
    First,
    Last,
    Lost,
}
fn stage(c: Care, w: Option<[u64; 2]>, t: u64) -> Stage {
    if c.full != 0 || (w.is_none() && c.health > 25) {
        return Stage::Safe;
    }
    match w {
        None => Stage::First,
        Some([1, due]) if t >= due => Stage::Last,
        Some([2, due]) if t >= due => Stage::Lost,
        _ => Stage::Safe,
    }
}
fn warning(db: &Path, k: Species) -> Result<Option<[u64; 2]>, ()> {
    run(
        db,
        &format!("SELECT stage,due FROM warnings WHERE slot={}", k as u8),
    )
}
pub(super) fn expired(k: Species) -> bool {
    path()
        .and_then(|db| warning(&db, k).ok().flatten())
        .is_some_and(|[stage, due]| stage == 2 && now() >= due)
}
pub(super) fn countdown(k: Species) -> Option<String> {
    let [level, due] = warning(&path()?, k).ok()??;
    let mins = due.saturating_sub(now()).div_ceil(60);
    Some(if level == 2 && mins == 0 {
        "Feeding deadline passed".into()
    } else if level == 2 {
        format!("Feed now! Loss in {}h {}m", mins / 60, mins % 60)
    } else {
        "Starving! Feed a meal".into()
    })
}
fn acknowledge(db: &Path, k: Species, last: bool, t: u64) -> Result<(), ()> {
    let (stage, delay) = if last { (2, FINAL) } else { (1, DAY) };
    run::<1>(
        db,
        &format!(
            "INSERT OR REPLACE INTO warnings VALUES({},{stage},{});",
            k as u8,
            t + delay
        ),
    )?;
    Ok(())
}
fn archive(db: &Path, p: Profile, k: Species, c: Care, t: u64) -> Result<Care, ()> {
    let Some([2, ended]) = warning(db, k)? else {
        return Err(());
    };
    if c.full != 0 || t < ended {
        return Err(());
    }
    let slot = k as u8;
    if run::<1>(
        db,
        &format!("SELECT count(*) FROM identity_v1 WHERE slot={slot}"),
    )? != Some([1])
    {
        return Err(());
    }
    let hatch = crate::genome::hatch(k, p.seed, t)?;
    let baby = Care::default();
    run::<1>(db,&format!("BEGIN IMMEDIATE;
        INSERT INTO memories(slot,name,seed,id0,id1,id2,id3,loci,born,ended,bond,cause)
        SELECT slot,coalesce((SELECT name FROM nicknames WHERE slot={slot}),''),seed,id0,id1,id2,id3,loci,born,{ended},{},1 FROM identity_v1 WHERE slot={slot};
        DELETE FROM nicknames WHERE slot={slot};
        DELETE FROM ties WHERE a={slot} OR b={slot};
        DELETE FROM habits WHERE slot={slot};
        INSERT OR REPLACE INTO care VALUES({slot},{},{},{},{},{},{t});
        {hatch} COMMIT;",c.bond,baby.full,baby.mood,baby.energy,baby.bond,baby.health))?;
    Ok(baby)
}
unsafe fn prompt(h: Handle, title: &str, msg: &str, flags: u32) -> i32 {
    social::cancel();
    edit(|s| s.modal = true);
    let response = MessageBoxW(h, wide(msg).as_ptr(), wide(title).as_ptr(), flags);
    edit(|s| s.modal = false);
    response
}
unsafe fn examine(h: Handle, db: &Path, p: Profile, k: Species) -> Result<bool, ()> {
    let id = k as u8;
    let mut c = if let Some(c) = access(db, id)? {
        c
    } else {
        let c = Care::default();
        run::<1>(
            db,
            &format!(
                "INSERT OR IGNORE INTO care VALUES({id},{},{},{},{},{},{});",
                c.full, c.mood, c.energy, c.bond, c.health, c.at
            ),
        )?;
        c
    };
    c.advance(now());
    let decision = stage(c, warning(db, k)?, now());
    if decision == Stage::Safe {
        return Ok(false);
    }
    let name = names::label(k);
    if decision == Stage::Lost {
        social::cancel();
        let fresh = archive(db, p, k, c, now())?;
        behavior::drive::forget(k);
        cues::forget(k);
        names::load(db);
        routines::forget(k);
        journal::remember(k, "Just hatched");
        edit(|s| {
            s.sessions[id as usize] = Some(fresh);
            if s.kind == k {
                s.care = fresh;
                s.visit = None;
                s.note = "A new life begins.";
            }
        });
        journal::load(db, p.seed)?;
        if state().kind == k {
            draw(h, pos(h), state().side, Pose::Idle);
            arm(h);
        }
        friends::sync();
        panel::paint(h);
        prompt(h,"In memory",&format!("{name} has died after prolonged hunger. Their story is in the Memorial. A new {} has hatched with a new identity. Your earned unlocks remain.",k.label()),0x40);
    } else {
        let last = decision == Stage::Last;
        let message = if last {
            "Final warning. If you choose No, this pet will die permanently in 6 hours without food, even while the app is closed."
        } else {
            "This pet is starving. If you choose No, a final warning will follow in 24 hours. Continued neglect causes permanent death."
        };
        let answer = prompt(
            h,
            "Urgent pet care",
            &format!(
                "{name} has no food and {} health.\n\n{message}\n\nFeed a meal now?",
                c.health
            ),
            0x34,
        );
        match answer {
            6 => {
                biome::switch(k);
                if state().kind == k {
                    act(h, Action::Meal);
                    panel::open(h);
                }
            }
            7 => acknowledge(db, k, last, now())?,
            _ => {}
        }
    }
    Ok(true)
}
pub(super) unsafe fn check(h: Handle) -> bool {
    let s = state();
    let Some(p) = s.profile else { return false };
    if s.modal || s.game.is_some() || s.grab.is_some() || s.page == Page::Alarm || s.save_error {
        return false;
    }
    let Some(db) = path() else { return false };
    if s.clock.active() || fullscreen(h) {
        return false;
    }
    for k in std::iter::once(s.kind).chain(Species::ALL.into_iter().filter(|&k| k != s.kind)) {
        if !p.allowed(k) {
            continue;
        }
        match examine(h, &db, p, k) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(()) => {
                edit(|s| s.save_error = true);
                return true;
            }
        }
    }
    false
}
fn entry(db: &Path, index: u64) -> Result<String, ()> {
    let fields = (1..=12)
        .map(|n| format!("coalesce(unicode(substr(name,{n},1)),0)"))
        .collect::<Vec<_>>()
        .join(",");
    let row=run::<18>(db,&format!("SELECT slot,seed,born,ended,bond,loci,{fields} FROM memories ORDER BY id DESC LIMIT 1 OFFSET {index}"))?.ok_or(())?;
    let k = *Species::ALL.get(row[0] as usize).ok_or(())?;
    let mut name: String = row[6..]
        .iter()
        .take_while(|&&x| x != 0)
        .filter_map(|&x| char::from_u32(x as u32))
        .collect();
    if name.is_empty() {
        name = k.name().into()
    }
    let hours = row[3].saturating_sub(row[2]) / 3600;
    let seed = row[1] as u32;
    Ok(format!("{name}   ·   {}\n{}   ·   {}   ·   {} coat\n\nTime together   {} days {} hours\nBond   {}/100\nCause   Prolonged hunger\nGenome v1   {:014X}",k.label(),progress::nature(k).name,progress::TRAITS[progress::secret(seed,k)].0,crate::sprite::pattern(seed,k).label(),hours/24,hours%24,row[4],row[5]))
}
pub(super) unsafe fn memorial(h: Handle) {
    let Some(db) = path() else { return };
    let Some([count]) = run::<1>(&db, "SELECT count(*) FROM memories")
        .ok()
        .flatten()
    else {
        return;
    };
    if count == 0 {
        prompt(h,"Memorial","No pets have passed away. All unlocked pets need food. You will receive two warnings before permanent loss.",0x40);
        return;
    }
    for i in 0..count {
        let Ok(mut body) = entry(&db, i) else { break };
        let more = i + 1 < count;
        if more {
            body.push_str("\n\nView the previous memory?");
        }
        if prompt(
            h,
            &format!("Memorial   ·   {} of {count}", i + 1),
            &body,
            if more { 4 } else { 0 },
        ) != 6
        {
            break;
        }
    }
}
#[test]
fn no_loss_before_two_warnings_and_archive_is_permanent() {
    use crate::genome::GeneRepository;
    let db = path().unwrap();
    let k = Species::Cat;
    let c = Care {
        full: 0,
        health: 10,
        bond: 82,
        ..Care::default()
    };
    let p = Profile::new(k, c);
    crate::save::store(&db, p, c).unwrap();
    crate::save::rename(&db, k as u8, "Mi'so").unwrap();
    let old = db.founders(p.seed).unwrap();
    let t = now();
    assert_eq!(stage(c, None, t + DAY * 30), Stage::First);
    acknowledge(&db, k, false, t).unwrap();
    assert_eq!(
        stage(c, warning(&db, k).unwrap(), t + DAY * 30),
        Stage::Last
    );
    assert!(archive(&db, p, k, c, t + DAY * 30).is_err());
    acknowledge(&db, k, true, t + DAY).unwrap();
    assert!(archive(&db, p, k, c, t + DAY + FINAL - 1).is_err());
    // A failed hatch must leave the old pet intact and no half-written memorial.
    run::<1>(&db, "CREATE TRIGGER fail_hatch BEFORE INSERT ON hatchlings BEGIN SELECT RAISE(ABORT,'test failure'); END;").unwrap();
    assert!(archive(&db, p, k, c, t + DAY + FINAL).is_err());
    assert_eq!(db.founders(p.seed).unwrap(), old);
    assert_eq!(
        run::<1>(&db, "SELECT count(*) FROM memories").unwrap(),
        Some([0])
    );
    assert_eq!(crate::save::nickname(&db, k as u8).unwrap(), "Mi'so");
    run::<1>(&db, "DROP TRIGGER fail_hatch").unwrap();
    archive(&db, p, k, c, t + DAY + FINAL + 900).unwrap();
    assert_eq!(
        run::<1>(&db, "SELECT ended FROM memories").unwrap(),
        Some([t + DAY + FINAL])
    );
    assert!(entry(&db, 0).unwrap().contains("Mi'so"));
    assert!(run::<1>(&db, "DELETE FROM memories").is_err());
    assert!(run::<1>(&db, "UPDATE memories SET bond=0").is_err());
    assert_ne!(
        db.founders(p.seed).unwrap()[k as usize].id,
        old[k as usize].id
    );
    assert_eq!(warning(&db, k).unwrap(), None);
    assert_eq!(access(&db, k as u8).unwrap().unwrap().bond, 5);
    assert!(archive(&db, p, k, c, t + DAY * 8).is_err());
}
#[test]
fn feeding_lifts_both_warning_stages() {
    let db = path().unwrap();
    let c = Care::default();
    let p = Profile::new(Species::Rabbit, c);
    for last in [false, true] {
        acknowledge(&db, p.main, last, 0).unwrap();
        crate::save::store(&db, p, c).unwrap();
        assert_eq!(warning(&db, p.main).unwrap(), None);
    }
}
