//! Validate our fixed array subset of TOML and generate a typed table.
//! Unknown triggers, icons, traits or poses also fail Rust compilation.
use std::{collections::BTreeSet, env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=cues.toml");
    let mut counts = [0; 6];
    let mut signatures = BTreeSet::new();
    let mut out = String::from("const CUES:[Cue;100]=[\n");
    for line in include_str!("cues.toml")
        .lines()
        .filter(|l| l.starts_with("cue_"))
    {
        let (key, fields) = line.split_once(" = ").unwrap();
        assert_eq!(key, format!("cue_{:03}", signatures.len() + 1));
        let row = fields
            .strip_prefix('[')
            .unwrap()
            .strip_suffix(']')
            .unwrap()
            .split(',')
            .map(|t| t.trim().trim_matches('"'))
            .collect::<Vec<_>>();
        let [family, event, pose, glyph, axis, weight, duration, cooldown, label] = row.as_slice()
        else {
            panic!("Invalid cue {key}")
        };
        let index = ["Ambient", "Emotion", "Food", "Play", "Explore", "Focus"]
            .iter()
            .position(|f| f == family)
            .unwrap();
        counts[index] += 1;
        assert!(
            signatures.insert((*event, *pose, *glyph)),
            "Duplicate cue {key}"
        );
        assert!(
            !label.is_empty()
                && weight.parse::<u16>().unwrap() > 0
                && duration.parse::<u16>().unwrap() > 0
                && cooldown.parse::<u16>().unwrap() > 0
        );
        out.push_str(&format!("Cue{{event:Event::{event},animation:Motion::{pose},icon:Icon::{glyph},axis:Axis::{axis},weight:{weight},ms:{duration},cooldown:{cooldown},label:{label:?}}},\n"));
    }
    assert_eq!(counts, [20, 20, 15, 15, 15, 15]);
    out.push_str("];");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("cues.rs"),
        out,
    )
    .unwrap();
}
