use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;

pub fn read_i32(handle: HANDLE, address: usize) -> i32 {
    let mut value: i32 = 0;
    let mut read = 0;

    unsafe {
        ReadProcessMemory(
            handle,
            address as _,
            &mut value as *mut _ as _,
            std::mem::size_of::<i32>(),
            Some(&mut read),
        )
        .expect("read failed");
    }

    value
}

use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;

pub fn write_i32(handle: HANDLE, address: usize, value: i32) {
    let mut written = 0;

    unsafe {
        WriteProcessMemory(
            handle,
            address as _,
            &value as *const _ as _,
            std::mem::size_of::<i32>(),
            Some(&mut written),
        )
        .expect("write failed");
    }
}