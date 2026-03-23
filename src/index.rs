use std::convert::TryInto;

/// Represents a pointer to a path string inside the PathArena.
/// We use u32 for the offset to save memory (supports up to 4GB of string data).
/// We use u16 for the length (limits single path length to 65,535 bytes).
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub start_offset: u32,
    pub length: u16,
}

/// A contiguous memory arena for storing file paths without fragmenting memory.
pub struct PathArena {
    /// The giant contiguous buffer holding raw path bytes
    pub arena: Vec<u8>,
    /// The flat table of entries pointing into the arena
    pub entries: Vec<Entry>,
}

impl PathArena {
    /// Creates a new, empty PathArena with pre-allocated capacity
    pub fn new() -> Self {
        Self {
            // Pre-allocate to avoid early reallocations. 
            // 10MB arena and space for ~100k entries is a good start.
            arena: Vec::with_capacity(10 * 1024 * 1024),
            entries: Vec::with_capacity(100_000),
        }
    }

    /// Inserts a raw byte path into the arena, returning its Entry ID.
    pub fn insert(&mut self, path: &[u8]) -> u32 {
        let start_offset: u32 = self.arena.len().try_into().expect("Arena exceeded 4GB limit");
        let length: u16 = path.len().try_into().expect("Path length exceeded 65KB limit");

        // Copy bytes into the contiguous arena
        self.arena.extend_from_slice(path);

        // Record the entry
        let entry_id = self.entries.len() as u32;
        self.entries.push(Entry { start_offset, length });

        entry_id
    }
}