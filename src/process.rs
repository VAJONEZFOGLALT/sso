use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_ALL_ACCESS};

pub fn open(pid: u32) -> HANDLE {
    unsafe {
        OpenProcess(PROCESS_ALL_ACCESS, false, pid)
            .expect("failed to open process")
    }
}