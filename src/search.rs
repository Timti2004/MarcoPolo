use crate::index::PathArena;
use bstr::ByteSlice;
use rayon::prelude::*;

/// Performs a parallel substring search over the entire path arena.
pub fn search(arena: &PathArena, query: &str) -> Vec<String> {
    let query_bytes = query.as_bytes();

    // par_iter() automatically chunks the work across CPU cores
    arena.entries.par_iter().filter_map(|entry| {
        let start = entry.start_offset as usize;
        let end = start + entry.length as usize;
        
        // Safely extract the slice from the arena
        let path_bytes = &arena.arena[start..end];

        // bstr's find() is heavily optimized (SIMD under the hood where possible)
        if path_bytes.find(query_bytes).is_some() {
            // Only allocate Strings for the matches we are actually returning
            Some(String::from_utf8_lossy(path_bytes).into_owned())
        } else {
            None
        }
    }).collect()
}