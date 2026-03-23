use crossbeam_channel::Sender;
use jwalk::WalkDir;
use std::path::Path;

#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;

/// Crawls a directory in parallel and sends raw path bytes down the channel.
pub fn crawl_directory<P: AsRef<Path>>(root: P, sender: Sender<Vec<u8>>) {
    // skip_hidden(false) ensures we index everything, like .config or .git
    let walker = WalkDir::new(root).skip_hidden(false);

    for entry in walker {
        // Gracefully ignore permission denied or broken symlink errors
        let Ok(dir_entry) = entry else { continue };
        let path = dir_entry.path();

        // Cross-platform byte extraction
        #[cfg(unix)]
        let bytes = path.as_os_str().as_bytes().to_vec();

        #[cfg(not(unix))]
        let bytes = path.to_string_lossy().into_owned().into_bytes();

        // Send the path to the indexer thread. If the receiver is dropped, 
        // the channel disconnects, and we safely break the loop.
        if sender.send(bytes).is_err() {
            break; 
        }
    }
}