//! The compiler's own memory: small pieces, of which it needs millions, are kept by their size and used
//! again. The version for every Linux has a C library whose memory is slow, and with this it is
//! as fast as the others.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;

/// Pieces of up to this size are kept, in steps of `STEP`. All others belong to the system.
const LARGEST: usize = 1024;
const STEP: usize = 16;
const BLOCK: usize = 256 << 10;

pub struct Memory;

struct Pieces {
    /// For each size, the first unused piece. It holds the address of the next one.
    unused: [*mut u8; LARGEST / STEP + 1],
    /// What is left of the last block.
    rest: *mut u8,
    left: usize,
}

thread_local! {
    static PIECES: UnsafeCell<Pieces> = const {
        UnsafeCell::new(Pieces { unused: [std::ptr::null_mut(); LARGEST / STEP + 1], rest: std::ptr::null_mut(), left: 0 })
    };
}

fn is_small(layout: Layout) -> bool {
    layout.size() <= LARGEST && layout.align() <= STEP
}

// SAFETY: a small piece is either in use or in one list of one thread. It may move to the list of another
// thread, which is fine because blocks are never given back. Nothing in here calls itself.
unsafe impl GlobalAlloc for Memory {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !is_small(layout) {
            return System.alloc(layout);
        }
        PIECES.with(|pieces| {
            let p = &mut *pieces.get();
            let class = layout.size().div_ceil(STEP);
            let found = p.unused[class];
            if !found.is_null() {
                p.unused[class] = *(found as *mut *mut u8);
                return found;
            }
            let size = class * STEP;
            if p.left < size {
                let block = System.alloc(Layout::from_size_align_unchecked(BLOCK, STEP));
                if block.is_null() {
                    return block;
                }
                (p.rest, p.left) = (block, BLOCK);
            }
            let new = p.rest;
            p.rest = new.add(size);
            p.left -= size;
            new
        })
    }

    #[inline]
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        if !is_small(layout) {
            return System.dealloc(at, layout);
        }
        PIECES.with(|pieces| {
            let first = &mut (*pieces.get()).unused[layout.size().div_ceil(STEP)];
            *(at as *mut *mut u8) = *first;
            *first = at;
        })
    }

    #[inline]
    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let new_layout = Layout::from_size_align_unchecked(size, layout.align());
        match (is_small(layout), is_small(new_layout)) {
            (false, false) => return System.realloc(at, layout, size),
            (true, true) if size.div_ceil(STEP) == layout.size().div_ceil(STEP) => return at,
            _ => {}
        }
        let new = self.alloc(new_layout);
        if !new.is_null() {
            std::ptr::copy_nonoverlapping(at, new, size.min(layout.size()));
            self.dealloc(at, layout);
        }
        new
    }
}
