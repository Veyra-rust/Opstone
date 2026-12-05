//! Stateful options with observable storage and lifetime in the stable C ABI.
use super::{
    allocation::{Block, Heap},
    cbytes, lock, Config,
};
use std::{
    ffi::{c_char, CStr},
    sync::{Arc, Mutex},
};

#[repr(C)]
struct NameNode {
    id: u32,
    name: [c_char; 32],
    next: usize,
}

#[derive(Clone)]
pub(super) struct CustomName(Arc<Mutex<Block>>);
impl CustomName {
    fn new(heap: Heap, id: u32, name: &CStr) -> Option<Self> {
        let block = heap.option_block::<NameNode>()?;
        let mut node = NameNode {
            id,
            name: [0; 32],
            next: 0,
        };
        cbytes(&mut node.name, name.to_bytes());
        // The block is sized and aligned for NameNode and outlives this entry.
        unsafe {
            (block.address as *mut NameNode).write(node);
        }
        Some(Self(Arc::new(Mutex::new(block))))
    }
    fn set(&self, name: &CStr) {
        let storage = lock(&self.0);
        let node = unsafe { &mut *(storage.address as *mut NameNode) };
        cbytes(&mut node.name, name.to_bytes());
    }
    pub(super) fn apply(&self, canonical: &CStr, printed: &mut [c_char]) {
        let storage = lock(&self.0);
        let node = unsafe { &*(storage.address as *const NameNode) };
        let new_len = node
            .name
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(node.name.len());
        let printed_len = printed
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(printed.len());
        let prefix = canonical.to_bytes().len();
        let Some(suffix_len) = printed_len.checked_sub(prefix) else {
            return;
        };
        // str_replace requires an extra unused byte after the terminator.
        if new_len + suffix_len >= printed.len() - 1 {
            return;
        }
        printed.copy_within(prefix..printed_len, new_len);
        printed[..new_len].copy_from_slice(&node.name[..new_len]);
        printed[new_len + suffix_len] = 0;
    }
}

pub(super) fn skip_width(cfg: &Config) -> usize {
    match cfg.arch {
        0 if cfg.mode & 16 != 0 => 2,
        0..=2 | 4 | 5 | 9 => 4,
        6 | 7 | 8 | 16 | 17 => 2,
        14 => 8,
        15 if cfg.mode & 4 != 0 => 2,
        15 => 4,
        _ => 1,
    }
}

pub(super) unsafe fn rename(h: &super::Engine, opt: Option<&super::bindings::cs_opt_mnem>) -> u32 {
    let Some(opt) = opt.filter(|m| m.id != 0) else {
        return super::OK;
    };
    if opt.mnemonic.is_null() {
        let removed = lock(&h.config).mnemonic.remove(&opt.id);
        drop(removed);
        return super::OK;
    }
    let text = unsafe { CStr::from_ptr(opt.mnemonic) };
    let existing = lock(&h.config).mnemonic.get(&opt.id).cloned();
    if let Some(name) = existing {
        name.set(text);
        return super::OK;
    }
    // User allocation hooks may inspect the handle during allocation or free.
    let Some(new) = CustomName::new(h.heap, opt.id, text) else {
        h.err.store(1, std::sync::atomic::Ordering::Relaxed);
        return 1;
    };
    let previous = lock(&h.config).mnemonic.insert(opt.id, new);
    drop(previous);
    super::OK
}
