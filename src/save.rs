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
const SCHEMA:&str="CREATE TABLE IF NOT EXISTS care(id INTEGER PRIMARY KEY,food INTEGER,mood INTEGER,energy INTEGER,bond INTEGER,health INTEGER,updated INTEGER);
CREATE TABLE IF NOT EXISTS desktop_friends(slot INTEGER PRIMARY KEY,x INTEGER,y INTEGER);
CREATE TABLE IF NOT EXISTS meadow_size(id INTEGER PRIMARY KEY,width INTEGER,height INTEGER,dpi INTEGER);
CREATE TABLE IF NOT EXISTS meadow(id INTEGER PRIMARY KEY,visible INTEGER,x INTEGER,y INTEGER);
CREATE TABLE IF NOT EXISTS focus_duration(id INTEGER PRIMARY KEY,seconds INTEGER);
CREATE TABLE IF NOT EXISTS focus(id INTEGER PRIMARY KEY,study INTEGER,rest INTEGER,relax INTEGER,deadline INTEGER,paused INTEGER,quiet INTEGER);
CREATE TABLE IF NOT EXISTS habits(slot INTEGER,activity INTEGER,day INTEGER,minute INTEGER,stamp INTEGER,PRIMARY KEY(slot,activity,day,minute));
CREATE TABLE IF NOT EXISTS nicknames(slot INTEGER PRIMARY KEY, name TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS home_v1(id INTEGER PRIMARY KEY, starter INTEGER, active INTEGER, seed INTEGER, last_day INTEGER, streak INTEGER, best INTEGER, catches INTEGER, strokes INTEGER, meals INTEGER, bond INTEGER, size INTEGER, above INTEGER, stay INTEGER);
CREATE TRIGGER IF NOT EXISTS keep_starter BEFORE UPDATE ON home_v1 WHEN NEW.starter != OLD.starter OR NEW.seed != OLD.seed BEGIN SELECT RAISE(ABORT,'Starter already chosen'); END;";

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

struct Connection {
    db: Db,
    api: &'static SqliteApi,
}
impl Drop for Connection {
    fn drop(&mut self) {
        unsafe {
            (self.api.close)(self.db);
        }
    }
}

impl Connection {
    fn open(path: &Path) -> Result<Self, ()> {
        use std::os::windows::ffi::OsStrExt;
        let api = sqlite_api()?;
        let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let mut db = null_mut();
        let status = unsafe { (api.open)(name.as_ptr(), &mut db) };
        if db.is_null() {
            return Err(());
        }
        let conn = Self { db, api };
        if status != 0 {
            return Err(());
        }
        conn.execute::<1>(SCHEMA)?;
        Ok(conn)
    }

    fn execute<const N: usize>(&self, query: &str) -> Result<Option<[u64; N]>, ()> {
        let sql = CString::new(query).map_err(|_| ())?;
        let mut result = None::<[u64; N]>;
        unsafe {
            let status = (self.api.exec)(
                self.db,
                sql.as_ptr(),
                Some(read::<N>),
                (&mut result as *mut Option<[u64; N]>).cast(),
                null_mut(),
            );
            if status != 0 {
                // RAISE(ABORT) cancels the statement but leaves BEGIN open.
                // Each caller owns a whole transaction. Never replay a partial batch.
                (self.api.exec)(self.db, c"ROLLBACK".as_ptr(), None, null_mut(), null_mut());
                return Err(());
            }
        }
        Ok(result)
    }
}

pub(crate) fn run<const N: usize>(path: &Path, query: &str) -> Result<Option<[u64; N]>, ()> {
    // Tests remove their temporary database after the last call.
    #[cfg(test)]
    {
        Connection::open(path)?.execute(query)
    }

    #[cfg(not(test))]
    {
        // Keep the handle on the UI thread. Never share a raw SQLite pointer.
        thread_local! {
            static CACHE: std::cell::RefCell<Option<(std::path::PathBuf, Connection)>> =
                const { std::cell::RefCell::new(None) };
        }
        CACHE.with(|cache| {
            let mut slot = cache.try_borrow_mut().map_err(|_| ())?;
            if slot.as_ref().is_none_or(|(p, _)| p != path) {
                *slot = Some((path.to_owned(), Connection::open(path)?));
            }
            let (_, conn) = slot.as_ref().ok_or(())?;
            let result = conn.execute(query);
            if result.is_err() {
                // Even a failed rollback cannot poison subsequent writes.
                *slot = None;
            }
            result
        })
    }
}

#[test]
fn rejected_batch_rolls_back_and_same_connection_can_save_again() {
    let file = path().unwrap();
    let db = Connection::open(&file).unwrap();
    db.execute::<1>("INSERT INTO care VALUES(0,45,62,74,5,90,1)")
        .unwrap();
    assert!(db
        .execute::<1>(
            "BEGIN IMMEDIATE;
        UPDATE care SET food=99 WHERE id=0;
        INSERT INTO care VALUES(0,0,0,0,0,0,0); COMMIT;"
        )
        .is_err());
    assert_eq!(
        db.execute("SELECT food FROM care WHERE id=0"),
        Ok(Some([45]))
    );
    db.execute::<1>("BEGIN IMMEDIATE; UPDATE care SET food=79 WHERE id=0; COMMIT;")
        .unwrap();
    drop(db);
    assert_eq!(access(&file, 0).unwrap().unwrap().full, 79);
    std::fs::remove_file(file).unwrap();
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
