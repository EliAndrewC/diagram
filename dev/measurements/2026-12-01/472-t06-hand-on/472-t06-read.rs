use std::io::Read;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut f = std::fs::File::open(&a[2]).unwrap();
    let mut n = 0usize;
    if a[1] == "stream" {
        let mut buf = vec![0u8; 64 * 1024];
        loop { let k = f.read(&mut buf).unwrap(); if k == 0 { break; } n += buf[..k].iter().filter(|&&b| b == b'"').count(); }
    } else if a[1] == "map" {
        use std::os::fd::AsRawFd;
        extern "C" { fn mmap(a: *mut u8, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8; }
        let len = f.metadata().unwrap().len() as usize;
        let m = unsafe { mmap(std::ptr::null_mut(), len, 1, 2 | 0x8000, f.as_raw_fd(), 0) };
        let v = unsafe { std::slice::from_raw_parts(m, len) };
        n = v.iter().filter(|&&b| b == b'"').count();
    } else if a[1] == "keep" {
        let len = f.metadata().unwrap().len() as usize;
        let mut v = Vec::with_capacity(len + 1);
        f.read_to_end(&mut v).unwrap();
        n = v.iter().filter(|&&b| b == b'"').count();
    }
    std::process::exit((n % 2) as i32 * 0);
}
