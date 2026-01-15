# FAT32 Mutator

Tools for creating, inspecting, and randomly mutating FAT32 filesystem images.

## Contents

- **Shell scripts** (using mtools) for creating and inspecting FAT32 images
- **Rust binary** (using the `fatfs` crate) for randomly mutating file contents

## Requirements

- `mtools` - for the shell scripts (`apt install mtools` / `brew install mtools`)
- `dosfstools` - for mkfs.fat (`apt install dosfstools`)
- Rust toolchain - for building the mutator binary

## Scripts

### `scripts/create_fat32.sh`

Creates a FAT32 image populated with randomly generated files and directories.

```bash
./scripts/create_fat32.sh [OPTIONS]

OPTIONS:
    -s, --size SIZE         Image size (default: 32M)
    -n, --name NAME         Output image filename (default: fat32.img)
    -d, --num-dirs N        Number of directories to create (default: 5)
    -f, --num-files N       Number of files to create (default: 20)
    --min-size BYTES        Minimum file size in bytes (default: 32KB)
    --max-size BYTES        Maximum file size in bytes (default: 5MB)
    -h, --help              Show help message
```

**Examples:**

```bash
# Create a 64MB image with 10 dirs and 50 files
./scripts/create_fat32.sh --size 64M --name test.img --num-dirs 10 --num-files 50

# Create a smaller image with fewer files
./scripts/create_fat32.sh -s 16M -d 3 -f 10
```

Files are filled with random binary data from `/dev/urandom` and distributed randomly across the generated directories.

### `scripts/inspect_fat32.sh`

Inspects a FAT32 image and displays its contents and metadata.

```bash
./scripts/inspect_fat32.sh <IMAGE_FILE>
```

**Output includes:**
- Volume information
- Boot sector details
- Recursive directory listing
- File/directory statistics

**Example:**

```bash
./scripts/inspect_fat32.sh fat32.img
```

## Rust Binary

### `fat32-mutator`

Opens a FAT32 image and randomly mutates content in 10 files.

**Build:**

```bash
cargo build --release
```

**Run:**

```bash
./target/release/fat32-mutator <IMAGE_FILE>
```

**What it does:**
1. Opens the FAT32 image
2. Walks the filesystem to find all files
3. Randomly selects 10 files (may hit the same file multiple times)
4. For each file, picks a random offset and writes 1-256 random bytes
5. Flushes all changes to disk

**Example:**

```bash
./target/release/fat32-mutator fat32.img
```

## Quick Start

```bash
# Install dependencies (Debian/Ubuntu)
sudo apt install mtools dosfstools

# Create a test image
./scripts/create_fat32.sh --size 256M --num-dirs 5 --num-files 20

# Inspect it
./scripts/inspect_fat32.sh fat32.img

# Build the mutator
cargo build --release

# Mutate some files
./target/release/fat32-mutator fat32.img

# Inspect again to see updated timestamps
./scripts/inspect_fat32.sh fat32.img
```

## Dependencies

### Rust Crates

- [`fatfs`](https://crates.io/crates/fatfs) - FAT filesystem implementation
- [`rand`](https://crates.io/crates/rand) - Random number generation
