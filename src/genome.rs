//! The species and original seed still resolve the visible coat and anatomy.
//! Seven paired loci add individual tendencies without changing old sprites.
use crate::{care::now, save::run, sprite::Species};
use std::path::Path;

pub const TREATS: [&str; 4] = ["Berry", "Oat", "Apple", "Honey"];

#[repr(usize)]
#[derive(Clone, Copy)]
pub enum Axis {
    Curiosity,
    Affection,
    Rest,
    Boldness,
    Appetite,
    Mischief,
    Focus,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Genome {
    pub version: u8,
    pub id: [u8; 16],
    pub generation: u16,
    pub parents: Option<[[u8; 16]; 2]>,
    pub seed: u32,
    pub kind: Species,
    // Each byte contains the dominant nibble followed by the recessive nibble.
    loci: [u8; 7],
}
pub trait GeneRepository {
    fn founders(&self, seed: u32) -> Result<[Genome; 6], ()>;
}
#[allow(dead_code)]
pub trait BreedingService {
    fn offspring(&self, parents: [Genome; 2]) -> Result<Genome, ()>;
}
impl Genome {
    pub fn founder(kind: Species, seed: u32, id: [u8; 16]) -> Self {
        let mut x = seed.wrapping_add((kind as u32 + 1).wrapping_mul(0x9e3779b9));
        let loci = std::array::from_fn(|_| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            (x >> 24) as u8
        });
        Self {
            version: 1,
            id,
            generation: 0,
            parents: None,
            kind,
            seed,
            loci,
        }
    }
    pub fn weight(self, axis: Axis) -> u32 {
        let locus = self.loci[axis as usize];
        (2 * (locus >> 4) as u32 + (locus & 15) as u32) / 3
    }
    pub fn treats(self) -> (&'static str, &'static str) {
        let treats = TREATS;
        let i = self.weight(Axis::Appetite) as usize % 4;
        (
            treats[i],
            treats[(i + 1 + self.weight(Axis::Curiosity) as usize % 3) % 4],
        )
    }
    fn packed(self) -> u64 {
        self.loci.iter().fold(0, |v, &b| (v << 8) | b as u64)
    }
    fn bytes(self) -> Vec<u8> {
        let mut out = vec![self.version, self.kind as u8];
        out.extend(self.id);
        out.extend(self.seed.to_be_bytes());
        out.extend(self.generation.to_be_bytes());
        out.push(self.parents.is_some() as u8);
        if let Some(parents) = self.parents {
            out.extend(parents.into_iter().flatten())
        }
        out.extend(self.loci);
        out
    }
    fn checksum(self) -> u32 {
        self.bytes()
            .into_iter()
            .fold(2166136261, |x, b| (x ^ b as u32).wrapping_mul(16777619))
    }
}
#[link(name = "ole32")]
extern "system" {
    fn CoCreateGuid(id: *mut [u32; 4]) -> i32;
}
pub fn hatch(k: Species, household: u32, t: u64) -> Result<String, ()> {
    let mut words = [0; 4];
    if unsafe { CoCreateGuid(&mut words) } != 0 {
        return Err(());
    }
    let [a, b, c, d] = words;
    let seed = a ^ d;
    let slot = k as u8;
    let g = Genome::founder(
        k,
        seed,
        std::array::from_fn(|i| words[i / 4].to_be_bytes()[i % 4]),
    );
    Ok(format!(
        "DELETE FROM identity_v1 WHERE slot={slot};
    INSERT INTO identity_v1 VALUES({slot},{seed},{a},{b},{c},{d},{},{},{t});
    INSERT OR REPLACE INTO hatchlings VALUES({slot},{household},{seed});",
        g.packed(),
        g.checksum()
    ))
}
impl GeneRepository for Path {
    fn founders(&self, seed: u32) -> Result<[Genome; 6], ()> {
        let mut result = Species::ALL.map(|k| Genome::founder(k, seed, [0; 16]));
        let mut sql = String::from("BEGIN IMMEDIATE;");
        for g in &mut result {
            let slot = g.kind as u8;
            let q = format!(
                "SELECT seed,id0,id1,id2,id3,loci,checksum FROM identity_v1 WHERE slot={slot}"
            );
            if let Some([old, a, b, c, d, loci, check]) = run::<7>(self, &q)? {
                if old != seed as u64 {
                    if old>u32::MAX as u64 || run::<1>(self,&format!("SELECT seed FROM hatchlings WHERE slot={slot} AND household={seed}"))?!=Some([old]) {return Err(())}
                    *g = Genome::founder(g.kind, old as u32, [0; 16]);
                }
                if [a, b, c, d].iter().any(|&n| n > u32::MAX as u64) {
                    return Err(());
                }
                g.id = std::array::from_fn(|i| ([a, b, c, d][i / 4] as u32).to_be_bytes()[i % 4]);
                if loci != g.packed() || check != g.checksum() as u64 {
                    return Err(());
                }
            } else {
                let mut words = [0; 4];
                if unsafe { CoCreateGuid(&mut words) } != 0 {
                    return Err(());
                }
                let [a, b, c, d] = words;
                g.id = std::array::from_fn(|i| words[i / 4].to_be_bytes()[i % 4]);
                sql.push_str(&format!(
                    "INSERT INTO identity_v1 VALUES({slot},{seed},{a},{b},{c},{d},{},{},{});",
                    g.packed(),
                    g.checksum(),
                    now()
                ));
            }
        }
        if sql.contains("INSERT") {
            sql.push_str("COMMIT;");
            run::<1>(self, &sql)?;
        }
        Ok(result)
    }
}
#[test]
fn migration_preserves_every_identity_and_rejects_wrong_seed() {
    let db = crate::save::path().unwrap();
    let set = db.founders(85).unwrap();
    assert_eq!(db.founders(85).unwrap(), set);
    assert!(db.founders(86).is_err());
    for (i, g) in set.iter().enumerate() {
        assert_ne!(g.treats().0, g.treats().1);
        assert!(!set[..i].iter().any(|x| x.id == g.id));
        for pose in [
            crate::sprite::Pose::Idle,
            crate::sprite::Pose::Bounce(4),
            crate::sprite::Pose::Nap(1),
        ] {
            assert_eq!(
                crate::sprite::render_styled(pose, g.kind, g.seed, 0),
                crate::sprite::render_styled(pose, Species::ALL[i], 85, 0)
            );
        }
    }
    assert!(run::<1>(&db, "UPDATE identity_v1 SET seed=1").is_err());
    std::fs::remove_file(db).unwrap();
}
