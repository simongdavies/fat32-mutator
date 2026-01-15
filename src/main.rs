use fatfs::{FileSystem, FsOptions};
use rand::seq::SliceRandom;
use rand::Rng;
use std::env;
use std::fs::OpenOptions;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::process;

/// Represents a file path within the FAT32 filesystem
#[derive(Debug, Clone)]
struct FatFilePath {
    path: String,
    size: u64,
}

/// Recursively collect all files from the filesystem
fn collect_files<T: Read + Write + Seek>(
    dir: fatfs::Dir<T>,
    current_path: &str,
    files: &mut Vec<FatFilePath>,
) -> io::Result<()> {
    for entry in dir.iter() {
        let entry = entry?;
        let name = entry.file_name();

        // Skip . and .. entries
        if name == "." || name == ".." {
            continue;
        }

        let full_path = if current_path.is_empty() {
            name.clone()
        } else {
            format!("{}/{}", current_path, name)
        };

        if entry.is_dir() {
            // Recurse into subdirectory
            let subdir = entry.to_dir();
            collect_files(subdir, &full_path, files)?;
        } else if entry.is_file() {
            let size = entry.len();
            if size > 0 {
                files.push(FatFilePath {
                    path: full_path,
                    size,
                });
            }
        }
    }
    Ok(())
}

/// Open a file by path, navigating through directories
fn open_file_by_path<'a, T: Read + Write + Seek>(
    root: &'a fatfs::Dir<T>,
    path: &str,
) -> io::Result<fatfs::File<'a, T>> {
    let parts: Vec<&str> = path.split('/').collect();

    if parts.len() == 1 {
        // File is in root directory
        root.open_file(parts[0])
    } else {
        // Navigate to the directory containing the file
        let mut current_dir = root.open_dir(parts[0])?;
        for i in 1..parts.len() - 1 {
            current_dir = current_dir.open_dir(parts[i])?;
        }
        current_dir.open_file(parts[parts.len() - 1])
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <fat32_image>", args[0]);
        eprintln!();
        eprintln!("Randomly mutates content in a file within a FAT32 image.");
        eprintln!();
        eprintln!("Example:");
        eprintln!("  {} fat32.img", args[0]);
        process::exit(1);
    }

    let image_path = &args[1];

    // Open the image file with read/write access
    let img_file = match OpenOptions::new().read(true).write(true).open(image_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error: Failed to open image '{}': {}", image_path, e);
            process::exit(1);
        }
    };

    // Open the FAT filesystem
    let fs = match FileSystem::new(img_file, FsOptions::new()) {
        Ok(fs) => fs,
        Err(e) => {
            eprintln!("Error: Failed to open FAT filesystem: {}", e);
            process::exit(1);
        }
    };

    let root_dir = fs.root_dir();

    // Collect all files
    let mut files: Vec<FatFilePath> = Vec::new();
    if let Err(e) = collect_files(root_dir, "", &mut files) {
        eprintln!("Error: Failed to enumerate files: {}", e);
        process::exit(1);
    }

    if files.is_empty() {
        eprintln!("No files found in the image.");
        process::exit(1);
    }

    println!("Found {} files in the image:", files.len());
    for f in &files {
        println!("  {} ({} bytes)", f.path, f.size);
    }
    println!();

    // Perform at least 10 mutations (could hit the same file multiple times)
    let num_mutations = 10;
    let mut rng = rand::thread_rng();

    println!("Performing {} random mutations...", num_mutations);
    println!();

    for i in 0..num_mutations {
        // Randomly select a file to mutate
        let selected_file = files.choose(&mut rng).unwrap().clone();

        println!("[Mutation {}/{}] Target: {}", i + 1, num_mutations, selected_file.path);

        // Re-get root_dir for each mutation
        let root_dir = fs.root_dir();

        // Open the selected file for writing
        let mut file = match open_file_by_path(&root_dir, &selected_file.path) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("  Error: Failed to open file '{}': {}", selected_file.path, e);
                continue;
            }
        };

        // Determine mutation parameters
        let file_size = selected_file.size as usize;

        // Choose a random position to mutate
        let mutation_offset = rng.gen_range(0..file_size);

        // Choose how many bytes to mutate (1 to 256 bytes, or up to remaining size)
        let max_mutation_size = std::cmp::min(256, file_size - mutation_offset);
        let mutation_size = if max_mutation_size > 0 {
            rng.gen_range(1..=max_mutation_size)
        } else {
            1
        };

        println!("  Offset: {} bytes, Size: {} bytes", mutation_offset, mutation_size);

        // Seek to the mutation position
        if let Err(e) = file.seek(SeekFrom::Start(mutation_offset as u64)) {
            eprintln!("  Error: Failed to seek: {}", e);
            continue;
        }

        // Generate random replacement content
        let mut new_content = vec![0u8; mutation_size];
        rng.fill(&mut new_content[..]);

        // Write the mutated content
        if let Err(e) = file.write_all(&new_content) {
            eprintln!("  Error: Failed to write: {}", e);
            continue;
        }

        // Flush the file
        if let Err(e) = file.flush() {
            eprintln!("  Error: Failed to flush: {}", e);
            continue;
        }

        println!("  Done!");
    }

    println!();
    println!("Successfully completed {} mutations.", num_mutations);
    println!("Changes have been flushed to the image.");
}
