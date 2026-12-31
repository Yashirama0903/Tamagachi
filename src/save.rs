//! Windows 11 ships SQLite. All SQL values written below are bounded integers.
use crate::{care::Care, progress::Profile};
use std::{
    ffi::{c_char, c_void, CStr, CString},
    path::Path,
    ptr::null_mut,
};
type Db = *mut c_void;
type Handler =
    unsafe extern "C" fn(*mut c_void, i32, *const *const c_char, *const *const c_char) -> i32;
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(name: *const u16, file: isize, flags: u32) -> isize;
    fn GetProcAddress(lib: isize, name: *const c_char) -> *const c_void;
}
type Open = unsafe extern "C" fn(*const u16, *mut Db) -> i32;
type Close = unsafe extern "C" fn(Db) -> i32;
type Exec =
    unsafe extern "C" fn(Db, *const c_char, Option<Handler>, *mut c_void, *mut *mut c_char) -> i32;
unsafe extern "C" fn read<const N: usize>(
    ctx: *mut c_void,
    n: i32,
    values: *const *const c_char,
    _: *const *const c_char,
) -> i32 {
    if n != N as i32 {
        return 1;
    }
    let mut numbers = [0u64; N];
    for (i, v) in numbers.iter_mut().enumerate() {
        let p = *values.add(i);
        if p.is_null() {
            return 1;
        }
        let Some(number) = CStr::from_ptr(p)
            .to_str()
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
        else {
            return 1;
        };
        *v = number;
    }
    *(ctx as *mut Option<[u64; N]>) = Some(numbers);
    0
}
#[cfg(test)]
pub fn path() -> Option<std::path::PathBuf> {
    Some(std::env::temp_dir().join(format!(
        "tamagachi-ui-{}-{}.sqlite3",
        std::process::id(),
        unsafe { GetCurrentThreadId() }
    )))
}
#[cfg(test)]
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThreadId() -> u32;
}
#[cfg(not(test))]
pub fn path() -> Option<std::path::PathBuf> {
    let dir = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Tamagachi");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join("care.sqlite3"))
}
const SCHEMA:&str="BEGIN IMMEDIATE;
CREATE TABLE IF NOT EXISTS care(id INTEGER PRIMARY KEY,food INTEGER,mood INTEGER,energy INTEGER,bond INTEGER,health INTEGER,updated INTEGER);
CREATE TABLE IF NOT EXISTS desktop_friends(slot INTEGER PRIMARY KEY,x INTEGER,y INTEGER);
CREATE TABLE IF NOT EXISTS meadow_size(id INTEGER PRIMARY KEY,width INTEGER,height INTEGER,dpi INTEGER);
CREATE TABLE IF NOT EXISTS meadow(id INTEGER PRIMARY KEY,visible INTEGER,x INTEGER,y INTEGER);
CREATE TABLE IF NOT EXISTS focus_duration(id INTEGER PRIMARY KEY,seconds INTEGER);
CREATE TABLE IF NOT EXISTS focus(id INTEGER PRIMARY KEY,study INTEGER,rest INTEGER,relax INTEGER,deadline INTEGER,paused INTEGER,quiet INTEGER);
CREATE TABLE IF NOT EXISTS habits(slot INTEGER,activity INTEGER,day INTEGER,minute INTEGER,stamp INTEGER,PRIMARY KEY(slot,activity,day,minute));
CREATE TABLE IF NOT EXISTS nicknames(slot INTEGER PRIMARY KEY, name TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS home_v1(id INTEGER PRIMARY KEY, starter INTEGER, active INTEGER, seed INTEGER, last_day INTEGER, streak INTEGER, best INTEGER, catches INTEGER, strokes INTEGER, meals INTEGER, bond INTEGER, size INTEGER, above INTEGER, stay INTEGER);
CREATE TABLE IF NOT EXISTS warnings(slot INTEGER PRIMARY KEY,stage INTEGER,due INTEGER);
CREATE TABLE IF NOT EXISTS memories(id INTEGER PRIMARY KEY,slot INTEGER,name TEXT,seed INTEGER,id0 INTEGER,id1 INTEGER,id2 INTEGER,id3 INTEGER,loci INTEGER,born INTEGER,ended INTEGER,bond INTEGER,cause INTEGER);
CREATE TRIGGER IF NOT EXISTS preserve_memories BEFORE UPDATE ON memories BEGIN SELECT RAISE(ABORT,'Read only memorial'); END;
CREATE TRIGGER IF NOT EXISTS keep_memories BEFORE DELETE ON memories BEGIN SELECT RAISE(ABORT,'Read only memorial'); END;
CREATE TABLE IF NOT EXISTS hatchlings(slot INTEGER PRIMARY KEY,household INTEGER,seed INTEGER);
CREATE TRIGGER IF NOT EXISTS recovered AFTER INSERT ON care WHEN NEW.food>0 BEGIN DELETE FROM warnings WHERE slot=NEW.id; END;
CREATE TABLE IF NOT EXISTS preferences(id INTEGER PRIMARY KEY, flags INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS ties(a INTEGER,b INTEGER,score INTEGER,activity INTEGER,stamp INTEGER,PRIMARY KEY(a,b),CHECK(0<=a AND a<b AND b<6 AND score BETWEEN 1 AND 100));
CREATE TABLE IF NOT EXISTS identity_v1(slot INTEGER PRIMARY KEY,seed INTEGER NOT NULL,id0 INTEGER,id1 INTEGER,id2 INTEGER,id3 INTEGER,loci INTEGER,checksum INTEGER,born INTEGER);
CREATE TRIGGER IF NOT EXISTS stable_identity BEFORE UPDATE ON identity_v1 BEGIN SELECT RAISE(ABORT,'Immutable identity'); END;
CREATE TRIGGER IF NOT EXISTS keep_starter BEFORE UPDATE ON home_v1 WHEN NEW.starter != OLD.starter OR NEW.seed != OLD.seed BEGIN SELECT RAISE(ABORT,'Starter already chosen'); END; COMMIT;";

// User text is never concatenated into SQL. Encode as bounded Unicode scalar
// values so apostrophes, accented names and emoji round-trip on either encoding.
pub fn rename(path: &Path, slot: u8, value: &str) -> Result<(), ()> {
    if value.encode_utf16().count() > 12 || value.chars().any(char::is_control) {
        return Err(());
    }
    let cmd = if value.is_empty() {
        format!("DELETE FROM nicknames WHERE slot={slot};")
    } else {
        let codes = value
            .chars()
            .map(|c| (c as u32).to_string())
            .collect::<Vec<_>>()
            .join(",");
        format!("INSERT OR REPLACE INTO nicknames VALUES({slot},char({codes}));")
    };
    run::<1>(path, &cmd).map(|_| ())
}
pub fn nickname(path: &Path, slot: u8) -> Result<String, ()> {
    let fields = (1..=12)
        .map(|n| format!("coalesce(unicode(substr(name,{n},1)),0)"))
        .collect::<Vec<_>>()
        .join(",");
    let chars = run::<12>(
        path,
        &format!("SELECT {fields} FROM nicknames WHERE slot={slot}"),
    )?
    .unwrap_or_default();
    chars
        .into_iter()
        .take_while(|n| *n != 0)
        .map(|n| char::from_u32(n as u32).ok_or(()))
        .collect()
}
pub fn access(path: &Path, slot: u8) -> Result<Option<Care>, ()> {
    let Some([a, b, c, d, e, t]) = run::<6>(
        path,
        &format!("SELECT food,mood,energy,bond,health,updated FROM care WHERE id={slot};"),
    )?
    else {
        return Ok(None);
    };
    if [a, b, c, d, e].iter().any(|n| *n > 100) {
        return Err(());
    }
    Ok(Some(Care {
        full: a as u8,
        mood: b as u8,
        energy: c as u8,
        bond: d as u8,
        health: e as u8,
        at: t,
    }))
}
pub fn profile(path: &Path) -> Result<Option<Profile>, ()> {
    let Some(nums)=run::<13>(path,"SELECT starter,active,seed,last_day,streak,best,catches,strokes,meals,bond,size,above,stay FROM home_v1 WHERE id=1;")? else{return Ok(None)};
    if nums.iter().any(|n| *n > u32::MAX as u64) {
        return Err(());
    }
    Profile::decode(nums.map(|n| n as u32)).map(Some).ok_or(())
}
pub fn store(path: &Path, p: Profile, c: Care) -> Result<(), ()> {
    let values = p.numbers().map(|n| n.to_string()).join(",");
    let slot = p.active as u8;
    let stmt=format!("BEGIN IMMEDIATE;
    INSERT OR REPLACE INTO care VALUES({slot},{},{},{},{},{},{});
    INSERT INTO home_v1 VALUES(1,{values}) ON CONFLICT(id) DO UPDATE SET
    starter=excluded.starter,active=excluded.active,seed=excluded.seed,last_day=excluded.last_day,
    streak=excluded.streak,best=excluded.best,catches=excluded.catches,strokes=excluded.strokes,
    meals=excluded.meals,bond=excluded.bond,size=excluded.size,above=excluded.above,stay=excluded.stay;
    COMMIT;",c.full,c.mood,c.energy,c.bond,c.health,c.at);
    run::<1>(path, &stmt).map(|_| ())
}
struct SqliteApi {
    open: Open,
    close: Close,
    exec: Exec,
}
unsafe impl Send for SqliteApi {}
unsafe impl Sync for SqliteApi {}

fn sqlite_api() -> Result<&'static SqliteApi, ()> {
    static API: std::sync::OnceLock<Option<SqliteApi>> = std::sync::OnceLock::new();
    API.get_or_init(|| unsafe {
        let name: Vec<u16> = "winsqlite3.dll\0".encode_utf16().collect();
        let lib = LoadLibraryExW(name.as_ptr(), 0, 0x800);
        if lib == 0 {
            return None;
        }
        let sym = |s: &CStr| {
            let p = GetProcAddress(lib, s.as_ptr());
            if p.is_null() {
                None
            } else {
                Some(p)
            }
        };
        let open: Open = std::mem::transmute(sym(c"sqlite3_open16")?);
        let close: Close = std::mem::transmute(sym(c"sqlite3_close")?);
        let exec: Exec = std::mem::transmute(sym(c"sqlite3_exec")?);
        Some(SqliteApi { open, close, exec })
    })
    .as_ref()
    .ok_or(())
}

static INIT_PATHS: std::sync::OnceLock<std::sync::Mutex<Vec<std::path::PathBuf>>> =
    std::sync::OnceLock::new();

fn is_initialized(path: &Path) -> bool {
    let lock = INIT_PATHS.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    lock.lock()
        .map(|v| v.iter().any(|p| p == path))
        .unwrap_or(false)
}

fn mark_initialized(path: &Path) {
    let lock = INIT_PATHS.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    if let Ok(mut v) = lock.lock() {
        if !v.iter().any(|p| p == path) {
            v.push(path.to_path_buf());
        }
    }
}

#[cfg(not(test))]
struct PooledDb {
    path: std::path::PathBuf,
    db: Db,
}
#[cfg(not(test))]
unsafe impl Send for PooledDb {}

#[cfg(not(test))]
static POOLED: std::sync::Mutex<Option<PooledDb>> = std::sync::Mutex::new(None);

pub(crate) fn run<const N: usize>(path: &Path, query: &str) -> Result<Option<[u64; N]>, ()> {
    let api = sqlite_api()?;
    let need_schema = !is_initialized(path);

    #[cfg(not(test))]
    {
        if let Ok(mut guard) = POOLED.lock() {
            let reuse = guard.as_ref().is_some_and(|p| p.path == path);
            if !reuse {
                if let Some(old) = guard.take() {
                    unsafe {
                        (api.close)(old.db);
                    }
                }
                use std::os::windows::ffi::OsStrExt;
                let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
                let mut db = null_mut();
                if unsafe { (api.open)(name.as_ptr(), &mut db) } != 0 {
                    if !db.is_null() {
                        unsafe {
                            (api.close)(db);
                        }
                    }
                    return Err(());
                }
                let schema_c = CString::new(SCHEMA).map_err(|_| ())?;
                let st = unsafe { (api.exec)(db, schema_c.as_ptr(), None, null_mut(), null_mut()) };
                if st != 0 {
                    unsafe {
                        (api.close)(db);
                    }
                    return Err(());
                }
                mark_initialized(path);
                *guard = Some(PooledDb {
                    path: path.to_path_buf(),
                    db,
                });
            }
            if let Some(pooled) = guard.as_ref() {
                let sql = CString::new(query).map_err(|_| ())?;
                let mut result = None::<[u64; N]>;
                let status = unsafe {
                    (api.exec)(
                        pooled.db,
                        sql.as_ptr(),
                        Some(read::<N>),
                        (&mut result as *mut Option<[u64; N]>).cast(),
                        null_mut(),
                    )
                };
                if status != 0 {
                    // Failed multi-statement writes must not poison the next pooled request.
                    unsafe {
                        (api.exec)(
                            pooled.db,
                            c"ROLLBACK".as_ptr(),
                            None,
                            null_mut(),
                            null_mut(),
                        );
                    }
                    return Err(());
                }
                return Ok(result);
            }
        }
    }

    use std::os::windows::ffi::OsStrExt;
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut db = null_mut();
    if unsafe { (api.open)(name.as_ptr(), &mut db) } != 0 {
        if !db.is_null() {
            unsafe {
                (api.close)(db);
            }
        }
        return Err(());
    }
    let mut result = None::<[u64; N]>;
    let mut status = if need_schema {
        let sql = CString::new(format!("{SCHEMA}{query}")).map_err(|_| {
            unsafe { (api.close)(db) };
        })?;
        unsafe {
            (api.exec)(
                db,
                sql.as_ptr(),
                Some(read::<N>),
                (&mut result as *mut Option<[u64; N]>).cast(),
                null_mut(),
            )
        }
    } else {
        let sql = CString::new(query).map_err(|_| {
            unsafe { (api.close)(db) };
        })?;
        unsafe {
            (api.exec)(
                db,
                sql.as_ptr(),
                Some(read::<N>),
                (&mut result as *mut Option<[u64; N]>).cast(),
                null_mut(),
            )
        }
    };
    if status != 0 && !need_schema {
        // File may have been recreated without schema; retry once with SCHEMA.
        result = None;
        if let Ok(sql) = CString::new(format!("{SCHEMA}{query}")) {
            status = unsafe {
                (api.exec)(
                    db,
                    sql.as_ptr(),
                    Some(read::<N>),
                    (&mut result as *mut Option<[u64; N]>).cast(),
                    null_mut(),
                )
            };
        }
    }
    unsafe {
        (api.close)(db);
    }
    if status == 0 {
        mark_initialized(path);
        Ok(result)
    } else {
        Err(())
    }
}
#[test]
fn roundtrip() {
    let p = std::env::temp_dir().join(format!("tamagachi-test-{}.sqlite3", std::process::id()));
    let c = Care::default();
    use crate::sprite::Species;
    run::<1>(&p, "INSERT INTO care VALUES(1,22,33,44,55,66,77);").unwrap();
    assert_eq!(profile(&p), Ok(None));
    let first = Profile::new(Species::RedPanda, c);
    store(&p, first, c).unwrap();
    assert_eq!(profile(&p), Ok(Some(first)));
    assert_eq!(access(&p, 0), Ok(Some(c)));
    assert_eq!(access(&p, 1).unwrap().unwrap().full, 22);
    let other = Profile::new(Species::Dragon, c);
    assert!(store(&p, other, c).is_err());
    assert_eq!(access(&p, 1).unwrap().unwrap().full, 22);
    assert_eq!(profile(&p), Ok(Some(first)));
    let mut next = first;
    next.catches = 5;
    next.switch(Species::Dragon);
    store(&p, next, c).unwrap();
    assert_eq!(profile(&p), Ok(Some(next)));
    assert_eq!(access(&p, 1), Ok(Some(c)));
    assert_eq!(nickname(&p, 0).unwrap(), "");
    rename(&p, 0, "O'Malley").unwrap();
    rename(&p, 1, "Pépé 🐾").unwrap();
    assert_eq!(nickname(&p, 0).unwrap(), "O'Malley");
    assert_eq!(nickname(&p, 1).unwrap(), "Pépé 🐾");
    assert!(rename(&p, 1, "1234567890123").is_err());
    rename(&p, 0, "").unwrap();
    assert_eq!(nickname(&p, 0).unwrap(), "");
    assert_eq!(profile(&p).unwrap(), Some(next));
    std::fs::remove_file(p).unwrap();
}
