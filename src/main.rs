use clap::Parser;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

mod video_features;
use video_features::{VideoFeatures, get_video_features_with_frames, compare_videos};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Directory containing videos to process
    #[arg(short, long)]
    directory: Option<String>,
    
    /// Path to new video for comparison
    #[arg(short, long)]
    compare: Option<String>,
    
    /// Database file path
    #[arg(short, long, default_value = "video_database.json")]
    database: String,
    
    /// Minimum similarity threshold (0.0-1.0)
    #[arg(short, long, default_value = "0.8")]
    threshold: f32,
}

#[derive(Serialize, Deserialize, Debug)]
struct VideoRecord {
    path: String,
    title: String,
    duration: f32,
    features: VideoFeatures,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    
    if let Some(directory) = args.directory {
        process_directory(&directory, &args.database)?;
    }
    
    if let Some(compare_path) = args.compare {
        compare_video(&compare_path, &args.database, args.threshold)?;
    }
    
    Ok(())
}

fn process_directory(directory: &str, database_path: &str) -> anyhow::Result<()> {
    println!("Processing videos in directory: {}", directory);
    let start_time = Instant::now();
    
    // Find all video files
    let video_files = find_video_files(directory)?;
    println!("Found {} video files", video_files.len());
    
    // Process videos in parallel (use more frames for database accuracy)
    let results: Vec<_> = video_files
        .par_iter()
        .map(|path| {
            let path_str = path.to_string_lossy();
            match process_single_video(&path_str) {
                Ok(record) => Some(record),
                Err(e) => {
                    eprintln!("Error processing {}: {}", path_str, e);
                    None
                }
            }
        })
        .collect();
    
    // Filter out errors and collect successful results
    let records: Vec<VideoRecord> = results.into_iter().flatten().collect();
    
    if records.is_empty() {
        eprintln!("Warning: No videos were successfully processed!");
        return Ok(());
    }
    
    // Save to database
    save_database(&records, database_path)?;
    
    println!("Successfully processed {} videos in {:?}", records.len(), start_time.elapsed());
    Ok(())
}

fn find_video_files(directory: &str) -> anyhow::Result<Vec<PathBuf>> {
    let extensions = [".3g2", ".3gp", ".aaf", ".asf", ".avchd", ".avi", ".bik", ".cam", ".dat", ".divx", ".drc",".dv", ".f4v", ".flv", ".gvi", ".m2p", ".m2ts", ".m2v", ".m4v", ".mkv", ".mov", ".mp2",".mp4", ".mpe", ".mpeg", ".mpg", ".mpv", ".mts", ".mxf", ".nsv", ".ogg", ".ogv", ".qt",".rm", ".rmvb", ".roq",".svi", ".swf", ".ts", ".vob", ".webm", ".wmv", ".wtv", ".yuv"];
    let mut video_files = Vec::new();
    
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_file() {
            if let Some(extension) = path.extension() {
                let formatted_ext = format!(".{}", extension.to_string_lossy().to_lowercase());
                if extensions.contains(&formatted_ext.as_str()) {
                    video_files.push(path);
                }
            }
        }
    }
    
    Ok(video_files)
}

fn process_single_video(video_path: &str) -> anyhow::Result<VideoRecord> {
    let start_time = Instant::now();
    
    // Use more frames for database videos
    let features = get_video_features_with_frames(video_path, 64)?;
    
    // Extract metadata
    let title = Path::new(video_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .to_string();
    
    let record = VideoRecord {
        path: video_path.to_string(),
        title,
        duration: features.duration,
        features,
    };
    
    println!("Processed {} in {:?}", video_path, start_time.elapsed());
    Ok(record)
}

fn save_database(records: &[VideoRecord], database_path: &str) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(records)?;
    fs::write(database_path, json)?;
    println!("Database saved to {}", database_path);
    Ok(())
}

fn load_database(database_path: &str) -> anyhow::Result<Vec<VideoRecord>> {
    let content = fs::read_to_string(database_path)?;
    let records: Vec<VideoRecord> = serde_json::from_str(&content)?;
    Ok(records)
}

fn compare_video(video_path: &str, database_path: &str, threshold: f32) -> anyhow::Result<()> {
    println!("Comparing video: {}", video_path);
    let start_time = Instant::now();
    
    // Load database
    let records = match load_database(database_path) {
        Ok(records) => records,
        Err(e) => {
            eprintln!("Error loading database: {}", e);
            return Ok(());
        }
    };
    
    println!("Loaded {} video records from database", records.len());
    
    if records.is_empty() {
        println!("No records found in database");
        return Ok(());
    }
    
    // Extract features from new video (fewer frames for speed)
    let new_features = match get_video_features_with_frames(video_path, 16) {
        Ok(features) => features,
        Err(e) => {
            eprintln!("Error extracting features from {}: {}", video_path, e);
            return Ok(());
        }
    };
    
    // Compare with all stored videos
    let mut similarities: Vec<(String, String, f32)> = records
        .par_iter()
        .map(|record| {
            let similarity = compare_videos(&new_features, &record.features);
            (record.path.clone(), record.title.clone(), similarity)
        })
        .collect();
    
    // Sort by similarity (descending)
    similarities.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());
    
    // Filter by threshold
    let matches: Vec<_> = similarities
        .into_iter()
        .filter(|(_, _, similarity)| *similarity >= threshold)
        .take(10) // Top 10 matches
        .collect();
    
    println!("Comparison completed in {:?}", start_time.elapsed());
    
    if matches.is_empty() {
        println!("No matches found above threshold {:.2}", threshold);
    } else {
        println!("\nTop matches:");
        println!("{:<5} {:<50} {:<30} {}", "Rank", "Path", "Title", "Similarity");
        println!("{}", "-".repeat(100));
        
        for (i, (path, title, similarity)) in matches.iter().enumerate() {
            println!("{:<5} {:<50} {:<30} {:.2}%", 
                    i + 1, 
                    truncate_string(path, 50), 
                    truncate_string(title, 30), 
                     similarity * 100.0);
        }
    }
    
    Ok(())
}

fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}