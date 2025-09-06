# Video Similarity Analyzer

This Rust-based tool processes and compares video files by extracting visual features and storing them in a JSON database for efficient similarity matching. It uses FFmpeg for video processing and provides a command-line interface (CLI) to process directories of videos or compare individual videos against a database.

## Features
- **Extract Video Features**: Analyzes videos to extract keyframes, color histograms, brightness, edge density, and metadata (duration, resolution).
- **Parallel Processing**: Uses Rayon for parallel processing of video files to improve performance.
- **Similarity Comparison**: Compares videos based on extracted features to identify similar content, useful for detecting duplicates or similar video snippets.
- **JSON Database**: Stores video features in a JSON file for quick access and comparison.
- **Customizable Parameters**: Adjust similarity thresholds and the number of frames used for feature extraction.

## Prerequisites
To use this tool, you need the following installed on your system:
- **Rust**: Install Rust and Cargo via [rustup](https://rustup.rs/).
- **FFmpeg**: Install FFmpeg (both `ffmpeg` and `ffprobe` commands must be available in your PATH). 
  - On Ubuntu/Debian: `sudo apt-get install ffmpeg`
  - On macOS: `brew install ffmpeg`
  - On Windows: Download from [FFmpeg website](https://ffmpeg.org/download.html) and add to PATH.
- **Git**: To clone the repository.

## Setup
1. **Clone the Repository**:
   ```bash
   git clone <repository-url>
   cd video-similarity-analyzer
   ```

2. **Build the Project**:
   Ensure you have Rust installed, then build the project using Cargo:
   ```bash
   cargo build --release
   ```

3. **Verify FFmpeg Installation**:
   Check that `ffmpeg` and `ffprobe` are accessible:
   ```bash
   ffmpeg -version
   ffprobe -version
   ```

## Usage
The tool provides a CLI with two main modes: processing a directory of videos to build a database, and comparing a single video against the database.

### Command-Line Options
Run the tool with the following command:
```bash
cargo run --release -- [OPTIONS]
```

Available options:
- `-d, --directory <PATH>`: Directory containing videos to process and add to the database.
- `-c, --compare <PATH>`: Path to a single video for comparison against the database.
- `-b, --database <PATH>`: Path to the JSON database file (default: `video_database.json`).
- `-t, --threshold <FLOAT>`: Minimum similarity threshold for matches (0.0 to 1.0, default: 0.8).

### Examples
1. **Process a Directory of Videos**:
   Process all supported video files in a directory and save their features to a JSON database:
   ```bash
   cargo run --release -- -d ./videos -b ./my_videos.json
   ```
   This will:
   - Scan the `./videos` directory for supported video formats (e.g., `.mp4`, `.avi`, `.mkv`, etc.).
   - Extract features from each video (using 64 frames for accuracy).
   - Save the results to `my_videos.json`.

2. **Compare a Video Against the Database**:
   Compare a single video to the database to find similar videos:
   ```bash
   cargo run --release -- -c ./test_video.mp4 -b ./my_videos.json -t 0.75
   ```
   This will:
   - Extract features from `test_video.mp4` (using 16 frames for speed).
   - Compare it against all videos in `my_videos.json`.
   - Display the top 10 matches with similarity scores above 0.75.

### Supported Video Formats
The tool supports a wide range of video formats, including but not limited to:
`.3g2`, `.3gp`, `.aaf`, `.asf`, `.avchd`, `.avi`, `.bik`, `.cam`, `.dat`, `.divx`, `.drc`, `.dv`, `.f4v`, `.flv`, `.gvi`, `.m2p`, `.m2ts`, `.m2v`, `.m4v`, `.mkv`, `.mov`, `.mp2`, `.mp4`, `.mpe`, `.mpeg`, `.mpg`, `.mpv`, `.mts`, `.mxf`, `.nsv`, `.ogg`, `.ogv`, `.qt`, `.rm`, `.rmvb`, `.roq`, `.svi`, `.swf`, `.ts`, `.vob`, `.webm`, `.wmv`, `.wtv`, `.yuv`

## Workflow
1. **Directory Processing**:
   - Scans the specified directory for video files.
   - Extracts features (keyframes, color histograms, brightness, edge density, metadata) from each video in parallel.
   - Saves the extracted features to a JSON database file.

2. **Video Comparison**:
   - Loads the JSON database.
   - Extracts features from the input video.
   - Compares the input video’s features against all database entries using a weighted similarity metric (70% keyframe hashes, 20% color histogram, 5% brightness, 5% edge density).
   - Outputs the top matches above the specified similarity threshold.

3. **Feature Extraction**:
   - Uses FFmpeg to extract evenly spaced frames (default: 16 for comparison, 64 for database processing).
   - Computes perceptual hashes (aHash) for keyframes.
   - Generates color histograms (8x8x8 bins) for color distribution.
   - Calculates average brightness and edge density for additional comparison metrics.

## Database Format
The database is stored as a JSON file (`video_database.json` by default) with the following structure:
```json
[
    {
        "path": "path/to/video.mp4",
        "title": "video",
        "duration": 120.5,
        "features": {
            "keyframe_hashes": [123456789, ...],
            "color_histogram": [0.1, 0.2, ...],
            "duration": 120.5,
            "resolution": [1920, 1080],
            "avg_brightness": 128.5,
            "edge_density": 0.3
        }
    },
    ...
]
```

## Performance Notes
- **Parallel Processing**: The tool uses Rayon to process videos in parallel, significantly reducing processing time for large directories.
- **Frame Count**: Database processing uses 64 frames for higher accuracy, while comparisons use 16 frames for speed. Adjust these values in the code if needed.
- **FFmpeg Dependency**: Ensure FFmpeg is optimized for your system to improve performance.

## Limitations
- Requires FFmpeg to be installed and accessible in the system PATH.
- Feature extraction accuracy depends on video quality and content.
- Similarity comparison is heuristic-based and may not detect all similar videos perfectly, especially for heavily edited content.

## Contributing
Contributions are welcome! To contribute:
1. Fork the repository.
2. Create a new branch for your feature or bug fix.
3. Submit a pull request with a clear description of your changes.

## License
This project is licensed under the MIT License. See the `LICENSE` file for details.