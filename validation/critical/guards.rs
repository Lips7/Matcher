
#[test]
#[cfg(all(target_os="linux",target_arch="x86_64"))]
fn critical_guarded_last_page() {
    unsafe extern "C" {
        fn mmap(hint:*mut u8,n:usize,prot:i32,flags:i32,fd:i32,off:isize)->*mut u8;
        fn mprotect(p:*mut u8,n:usize,prot:i32)->i32;
        fn munmap(p:*mut u8,n:usize)->i32;
    }
    const PAGE:usize=4096;
    unsafe {
        let p=mmap(std::ptr::null_mut(),PAGE*2,3,0x22,-1,0);
        assert_ne!(p as usize,usize::MAX);
        assert_eq!(mprotect(p.add(PAGE),PAGE,0),0);
        p.write_bytes(0x88,PAGE);
        for n in 0..=136 {
            let bytes=std::slice::from_raw_parts(p.add(PAGE-n),n);
            for backend in Backend::supported() {
                compare(backend, &[[[255;16];2];3],bytes);
                compare(backend, &[[255;64];6],bytes);
                compare(backend, &[[255;64];2],bytes);
            }
        }
        assert_eq!(munmap(p,2*PAGE),0);
    }
}
