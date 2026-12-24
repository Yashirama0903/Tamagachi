//! Windows 11 ships SQLite. All SQL values written below are bounded integers.
use crate::care::Care;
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
    fn FreeLibrary(lib: isize) -> i32;
}
struct Sqlite(isize);
impl Drop for Sqlite {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}
type Open = unsafe extern "C" fn(*const u16, *mut Db) -> i32;
type Close = unsafe extern "C" fn(Db) -> i32;
type Exec =
    unsafe extern "C" fn(Db, *const c_char, Option<Handler>, *mut c_void, *mut *mut c_char) -> i32;
impl Sqlite {
    fn symbol(&self, name: &CStr) -> Result<*const c_void, ()> {
        let p = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if p.is_null() {
            Err(())
        } else {
            Ok(p)
        }
    }
}
unsafe extern "C" fn read(
    ctx: *mut c_void,
    n: i32,
    values: *const *const c_char,
    _: *const *const c_char,
) -> i32 {
    if n != 6 {
        return 1;
    }
    let mut numbers = [0u64; 6];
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
    let [a, b, c, d, e, t] = numbers;
    if [a, b, c, d, e].iter().any(|v| *v > 100) {
        return 1;
    }
    *(ctx as *mut Option<Care>) = Some(Care {
        full: a as u8,
        mood: b as u8,
        energy: c as u8,
        bond: d as u8,
        health: e as u8,
        at: t,
    });
    0
}
pub fn path() -> Option<std::path::PathBuf> {
    let dir = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Tamagachi");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join("care.sqlite3"))
}
pub fn access(path: &Path, slot: u8, write: Option<Care>) -> Result<Option<Care>, ()> {
    use std::os::windows::ffi::OsStrExt;
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let library = unsafe {
        LoadLibraryExW(
            "winsqlite3.dll\0"
                .encode_utf16()
                .collect::<Vec<_>>()
                .as_ptr(),
            0,
            0x800,
        )
    };
    if library == 0 {
        return Err(());
    }
    let lib = Sqlite(library);
    let open: Open = unsafe { std::mem::transmute(lib.symbol(c"sqlite3_open16")?) };
    let close: Close = unsafe { std::mem::transmute(lib.symbol(c"sqlite3_close")?) };
    let exec: Exec = unsafe { std::mem::transmute(lib.symbol(c"sqlite3_exec")?) };
    let mut db = null_mut();
    if unsafe { open(name.as_ptr(), &mut db) } != 0 {
        if !db.is_null() {
            unsafe {
                close(db);
            }
        }
        return Err(());
    }
    let mut result = None::<Care>;
    let cmd = match write {
        Some(c) => format!(
            "INSERT OR REPLACE INTO care VALUES({slot},{},{},{},{},{},{});",
            c.full, c.mood, c.energy, c.bond, c.health, c.at
        ),
        None => format!("SELECT food,mood,energy,bond,health,updated FROM care WHERE id={slot};"),
    };
    let sql=CString::new(format!("CREATE TABLE IF NOT EXISTS care(id INTEGER PRIMARY KEY,food INTEGER,mood INTEGER,energy INTEGER,bond INTEGER,health INTEGER,updated INTEGER);{cmd}")).unwrap();
    let status = unsafe {
        exec(
            db,
            sql.as_ptr(),
            Some(read),
            (&mut result as *mut Option<Care>).cast(),
            null_mut(),
        )
    };
    unsafe {
        close(db);
    }
    if status == 0 {
        Ok(result)
    } else {
        Err(())
    }
}
#[test]
fn roundtrip() {
    let p = std::env::temp_dir().join(format!("tamagachi-test-{}.sqlite3", std::process::id()));
    let c = Care::default();
    access(&p, 0, Some(c)).unwrap();
    assert_eq!(access(&p, 0, None), Ok(Some(c)));
    assert_eq!(access(&p, 1, None), Ok(None));
    std::fs::remove_file(p).unwrap();
}
