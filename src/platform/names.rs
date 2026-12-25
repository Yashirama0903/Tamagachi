//! Optional per-species nicknames. Only an explicit edit opens a focused
//! Windows dialog. Clearing the box restores the species' original name.
use super::*;
use std::cell::RefCell;
thread_local! {static NAMES:RefCell<[String;6]>=RefCell::new(Default::default());}
pub(super) fn load(path: &std::path::Path) {
    NAMES.with(|names| {
        *names.borrow_mut() =
            std::array::from_fn(|slot| crate::save::nickname(path, slot as u8).unwrap_or_default())
    });
}
fn custom(k: Species) -> String {
    NAMES.with(|names| names.borrow()[k as usize].clone())
}
pub(super) fn label(k: Species) -> String {
    let name = custom(k);
    if name.is_empty() {
        k.name().to_owned()
    } else {
        name
    }
}
fn save(k: Species, value: &str) -> bool {
    let value = value.trim();
    let Some(path) = crate::save::path() else {
        return false;
    };
    if crate::save::rename(&path, k as u8, value).is_err() {
        return false;
    }
    NAMES.with(|names| names.borrow_mut()[k as usize] = value.into());
    true
}
#[link(name = "user32")]
extern "system" {
    fn DialogBoxIndirectParamW(
        instance: Handle,
        template: *const u32,
        parent: Handle,
        callback: Proc,
        param: isize,
    ) -> isize;
    fn EnableWindow(h: Handle, enable: i32) -> i32;
    fn SetActiveWindow(h: Handle) -> Handle;
    fn EndDialog(h: Handle, result: isize) -> i32;
    fn SendDlgItemMessageW(h: Handle, id: i32, msg: u32, w: usize, l: isize) -> isize;
    fn SetDlgItemTextW(h: Handle, id: i32, text: *const u16) -> i32;
    fn GetDlgItemTextW(h: Handle, id: i32, text: *mut u16, n: i32) -> u32;
    fn SetWindowLongPtrW(h: Handle, index: i32, value: isize) -> isize;
    fn GetWindowLongPtrW(h: Handle, index: i32) -> isize;
}
fn template(k: Species) -> Vec<u32> {
    // Standard DLGTEMPLATE, dimensions in dialog units. DWORD-align items.
    let mut w = vec![0x08c0u16, 0x80c8, 0, 0, 4, 0, 0, 217, 97, 0, 0];
    w.extend(wide(&format!("Name your {}", k.label().to_lowercase())));
    w.push(10);
    w.extend(wide("Segoe UI"));
    let mut item = |class, x, y, width, height, id, style: u32, ex, text: &str| {
        if w.len() % 2 != 0 {
            w.push(0)
        }
        w.extend([
            style as u16,
            (style >> 16) as u16,
            ex,
            0,
            x,
            y,
            width,
            height,
            id,
            0xffff,
            class,
        ]);
        w.extend(wide(text));
        w.push(0);
    };
    item(
        0x82,
        10,
        8,
        199,
        24,
        100,
        0x50000000,
        0,
        &format!("Up to 12 characters. Leave blank for {}.", k.name()),
    );
    item(0x81, 10, 34, 197, 20, 101, 0x50810080, 0x200, "");
    item(0x80, 85, 66, 57, 20, 2, 0x50010000, 0, "Cancel");
    item(0x80, 150, 66, 57, 20, 1, 0x50010001, 0, "Save");
    if w.len() % 2 != 0 {
        w.push(0)
    }
    w.chunks_exact(2)
        .map(|n| n[0] as u32 | ((n[1] as u32) << 16))
        .collect()
}
unsafe extern "system" fn dialog(h: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        0x110 => {
            SetWindowLongPtrW(h, -21, lp);
            let k = Species::ALL[lp as usize];
            SendDlgItemMessageW(h, 101, 0xc5, 12, 0);
            SetDlgItemTextW(h, 101, wide(&custom(k)).as_ptr());
            SendDlgItemMessageW(h, 101, 0xb1, 0, -1);
            #[cfg(test)]
            {
                SetDlgItemTextW(h, 101, wide("Scout").as_ptr());
                PostMessageW(h, 0x111, 1, 0);
            }
            1
        }
        0x111 if wp & 65535 == 1 => {
            let k = Species::ALL[GetWindowLongPtrW(h, -21) as usize];
            let mut buf = [0u16; 13];
            let n = GetDlgItemTextW(h, 101, buf.as_mut_ptr(), 13) as usize;
            if String::from_utf16(&buf[..n]).is_ok_and(|text| save(k, &text)) {
                EndDialog(h, 1);
            } else {
                SetDlgItemTextW(h, 100, wide("Could not save. Try a shorter name.").as_ptr());
                #[cfg(test)]
                EndDialog(h, 0);
            }
            1
        }
        0x10 | 0x111 if msg == 0x10 || wp & 65535 == 2 => {
            EndDialog(h, 0);
            1
        }
        _ => 0,
    }
}
pub(super) unsafe fn prompt(h: Handle) {
    let s = state();
    let k = s.detail.unwrap_or(s.kind);
    if s.profile.is_some_and(|p| !p.allowed(k)) {
        return;
    }
    let previous = GetForegroundWindow();
    let tpl = template(k);
    // An owned modal dialog would forcibly activate the no-activate panel
    // when it closes. Disable the panel explicitly for the modal loop.
    EnableWindow(s.panel, 0);
    EnableWindow(h, 0);
    let result = DialogBoxIndirectParamW(
        GetModuleHandleW(null()),
        tpl.as_ptr(),
        0,
        dialog,
        k as isize,
    );
    EnableWindow(h, 1);
    EnableWindow(s.panel, 1);
    // Windows can activate the no-activate owner when a modal dialog closes.
    // Restore only if the user hasn't already switched to another application.
    let active = GetForegroundWindow();
    if active == h || active == s.panel {
        // Hand off while the dialog's thread still has foreground rights.
        if previous != 0 && previous != h && previous != s.panel {
            SetForegroundWindow(previous);
        }
        let current = GetForegroundWindow();
        if current == h || current == s.panel {
            SetActiveWindow(0);
        }
    }
    if result == 1 && s.tray {
        notify(h, 1);
    }
    if result < 0 {
        MessageBoxW(
            s.panel,
            wide("Could not open the name editor.").as_ptr(),
            wide(NAME).as_ptr(),
            0x10,
        );
    }
    panel::paint(h);
}
