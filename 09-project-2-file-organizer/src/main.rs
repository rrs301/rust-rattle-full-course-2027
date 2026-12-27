// Chapter 9: PROJECT 2 - Automatic file organizer
//
// Moves every file in test_files into Documents, Images, Archives or Others.
//
// Run it: cargo run (then look inside test_files. To start again: git restore test_files and
// delete the new folders)
//
// Practice: Add support for audio files: extend the match statement in get_category to sort
// ".mp3" and ".wav" files into an "Audio" folder, touch test_files/song.mp3, and run the
// program to verify it sorts correctly.

use std::fs;
use std::path::Path;
use std::io;

// Chooses the folder name for a file ending.
fn get_category(extension: &str) -> &'static str {
    match extension {
        // | means "or".
        "txt" | "pdf" => "Documents",
        "png" | "jpg" => "Images",
        "zip" | "tar" => "Archives",
        // _ catches every ending that is not listed above.
        _ => "Others",
    }
}

// main can return an error too, so we can use ? inside it.
fn main() -> io::Result<()> {
    // The folder to tidy. Keep the test folder until you trust the program.
    let target_dir = "./test_files";
    let entries = fs::read_dir(target_dir)?;

    for entry in entries {
        // Reading a single entry can fail as well.
        let entry = entry?;
        let path = entry.path();

        // Skip folders, so the sorted folders stay where they are.
        if path.is_file() {
            // Not every file has an ending. Then we use an empty text.
            let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");
            let category = get_category(extension);
            // join builds the path with the right slash for Windows, Mac and Linux.
            let dest_dir = Path::new(target_dir).join(category);
            let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
            let dest_path = dest_dir.join(file_name);
            // Creates the folder. It is fine when the folder already exists.
            fs::create_dir_all(&dest_dir)?;
            // Moves the file. Careful: a file with the same name in that folder can be
            // replaced.
            fs::rename(&path, &dest_path)?;

            println!("Moved {} -> {}/{}", file_name, category, file_name);
        }
    }

    Ok(())
}
