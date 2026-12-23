use satzcore::Times;

#[cfg(windows)]
pub fn read() -> (Option<Times>, Option<String>) {
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::{Threading::GetSystemTimes, SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX}},
    };
    let value = |v: FILETIME| ((v.dwHighDateTime as u64) << 32) | v.dwLowDateTime as u64;
    let empty = || FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut idle, mut kernel, mut user) = (empty(), empty(), empty());
    // Each pointer addresses distinct writable storage valid for the call.
    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
    let times = (ok != 0).then(|| Times {
        idle: value(idle), kernel: value(kernel), user: value(user),
    });
    // MEMORYSTATUSEX is a plain integer record. Set its size before use.
    let mut mem: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    let ok = unsafe { GlobalMemoryStatusEx(&mut mem) };
    let memory = (ok != 0 && mem.ullTotalPhys >= mem.ullAvailPhys).then(|| {
        let gib = 1_073_741_824.0;
        format!("{:.1} / {:.1} GiB", (mem.ullTotalPhys - mem.ullAvailPhys) as f64 / gib,
                mem.ullTotalPhys as f64 / gib)
    });
    (times, memory)
}

#[cfg(not(windows))]
pub fn read() -> (Option<Times>, Option<String>) { (None,None) }
