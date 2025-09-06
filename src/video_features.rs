// use serde::{Deserialize, Serialize};
// use std::process::Command;
// use anyhow::{Result, Context};

// #[derive(Debug, Clone, Serialize, Deserialize)]
// pub struct VideoFeatures {
//     pub keyframe_hashes: Vec<u64>,
//     pub color_histogram: Vec<f32>,
//     pub duration: f32,
//     pub resolution: (u32, u32),
//     pub avg_brightness: f32,
//     pub edge_density: f32,
// }

// pub fn get_video_features(video_path: &str) -> Result<VideoFeatures> {
//     let features = extract_all_features(video_path)
//         .with_context(|| format!("Failed to extract features from {}", video_path))?;
//     Ok(features)
// }

// fn extract_all_features(video_path: &str) -> Result<VideoFeatures> {
//     // 1. Quick metadata extraction with better error handling
//     let (duration, resolution) = extract_metadata(video_path)?;
    
//     // 2. Extract keyframes only (massively faster)
//     let keyframes = extract_keyframes_ultrafast(video_path, 8)?; // Only 8 keyframes
    
//     // 3. Extract features from keyframes
//     let mut keyframe_hashes = Vec::new();
//     let mut all_colors = Vec::new();
//     let mut brightness_sum = 0.0;
//     let mut edge_density_sum = 0.0;
    
//     for frame in keyframes {
//         // Fast perceptual hash
//         let hash = ultrafast_hash(&frame);
//         keyframe_hashes.push(hash);
        
//         // Quick color analysis
//         let colors = quick_color_analysis(&frame);
//         all_colors.extend(colors);
        
//         // Brightness and edge analysis
//         brightness_sum += calculate_brightness(&frame);
//         edge_density_sum += calculate_edge_density(&frame);
//     }
    
//     let color_histogram = create_color_histogram(&all_colors);
//     let avg_brightness = if !keyframe_hashes.is_empty() {
//         brightness_sum / keyframe_hashes.len() as f32
//     } else {
//         0.0
//     };
    
//     let edge_density = if !keyframe_hashes.is_empty() {
//         edge_density_sum / keyframe_hashes.len() as f32
//     } else {
//         0.0
//     };
    
//     Ok(VideoFeatures {
//         keyframe_hashes,
//         color_histogram,
//         duration,
//         resolution,
//         avg_brightness,
//         edge_density,
//     })
// }

// // Ultra-fast keyframe extraction using FFmpeg with better error handling
// fn extract_keyframes_ultrafast(video_path: &str, max_frames: usize) -> Result<Vec<Vec<u8>>> {
//     // Quote the path to handle special characters
//     // let quoted_path = format!("\"{}\"", video_path);
    
//     let output = Command::new("ffmpeg")
//         .args([
//             "-i", video_path,
//             "-vf", "select='eq(pict_type,I)'", // Only keyframes
//             "-vframes", &max_frames.to_string(),
//             "-f", "rawvideo",
//             "-pix_fmt", "rgb24",
//             "-s", "48x27", // Very small for speed
//             "-v", "quiet",
//             "-hide_banner",
//             "-"
//         ])
//         .output()
//         .with_context(|| format!("Failed to run ffmpeg on {}", video_path))?;
    
//     if !output.status.success() {
//         // Log the error but don't fail completely
//         let stderr = String::from_utf8_lossy(&output.stderr);
//         eprintln!("FFmpeg warning for {}: {}", video_path, stderr);
//     }
    
//     // Parse into frames - be more lenient
//     let frame_size = 48 * 27 * 3;
//     let mut frames = Vec::new();
    
//     // Handle case where no keyframes are found
//     if output.stdout.is_empty() {
//         // Try extracting regular frames as fallback
//         return extract_regular_frames_fallback(video_path, 4);
//     }
    
//     for chunk in output.stdout.chunks(frame_size) {
//         if chunk.len() == frame_size {
//             frames.push(chunk.to_vec());
//         }
//     }
    
//     // If no keyframes found, try regular frames
//     if frames.is_empty() {
//         return extract_regular_frames_fallback(video_path, 4);
//     }
    
//     Ok(frames)
// }

// // Fallback method to extract regular frames
// fn extract_regular_frames_fallback(video_path: &str, frame_count: usize) -> Result<Vec<Vec<u8>>> {
//     let output = Command::new("ffmpeg")
//         .args([
//             "-i", video_path,
//             "-vf", &format!("fps={}/duration", frame_count), // Sample frames throughout video
//             "-vframes", &frame_count.to_string(),
//             "-f", "rawvideo",
//             "-pix_fmt", "rgb24",
//             "-s", "48x27",
//             "-v", "quiet",
//             "-hide_banner",
//             "-"
//         ])
//         .output()
//         .with_context(|| format!("Failed fallback frame extraction for {}", video_path))?;
    
//     let frame_size = 48 * 27 * 3;
//     let mut frames = Vec::new();
    
//     for chunk in output.stdout.chunks(frame_size) {
//         if chunk.len() == frame_size {
//             frames.push(chunk.to_vec());
//         }
//     }
    
//     Ok(frames)
// }

// // Fast metadata extraction with better error handling
// fn extract_metadata(video_path: &str) -> Result<(f32, (u32, u32))> {
//     let output = Command::new("ffprobe")
//         .args([
//             "-v", "quiet",
//             "-show_entries", "format=duration:stream=width,height",
//             "-of", "csv=p=0",
//             "-i", video_path
//         ])
//         .output()
//         .with_context(|| format!("Failed to run ffprobe on {}", video_path))?;
    
//     if !output.status.success() {
//         let stderr = String::from_utf8_lossy(&output.stderr);
//         eprintln!("FFprobe warning for {}: {}", video_path, stderr);
//         // Return default values instead of failing
//         return Ok((0.0, (0, 0)));
//     }
    
//     let output_str = String::from_utf8(output.stdout)
//         .with_context(|| format!("Invalid UTF-8 from ffprobe for {}", video_path))?;
    
//     let clean_output = output_str.trim().replace("\n", ",").replace("\r", "");
//     let parts: Vec<&str> = clean_output.split(',').collect();
    
//     if parts.is_empty() || parts[0].is_empty() {
//         return Ok((0.0, (0, 0)));
//     }
    
//     let duration = parts[0].parse::<f32>().unwrap_or(0.0);
//     let width = if parts.len() > 1 { parts[1].parse::<u32>().unwrap_or(0) } else { 0 };
//     let height = if parts.len() > 2 { parts[2].parse::<u32>().unwrap_or(0) } else { 0 };
    
//     Ok((duration, (width, height)))
// }

// // Ultra-fast perceptual hash
// fn ultrafast_hash(frame: &[u8]) -> u64 {
//     // Simple average hash for maximum speed
//     let mut hash: u64 = 0;
//     let avg = calculate_frame_average(frame);
    
//     for (i, &pixel) in frame.iter().enumerate().take(64) {
//         if pixel as f32 > avg {
//             hash |= 1 << i;
//         }
//     }
//     hash
// }

// fn calculate_frame_average(frame: &[u8]) -> f32 {
//     if frame.is_empty() {
//         return 0.0;
//     }
//     let sum: u32 = frame.iter().map(|&b| b as u32).sum();
//     sum as f32 / frame.len() as f32
// }

// fn quick_color_analysis(frame: &[u8]) -> Vec<(u8, u8, u8)> {
//     let mut colors = Vec::new();
//     let step = (frame.len() / 3).max(50); // Sample more pixels for better accuracy
    
//     for i in (0..frame.len().saturating_sub(2)).step_by(step) {
//         colors.push((frame[i], frame[i + 1], frame[i + 2]));
//     }
    
//     colors
// }

// fn create_color_histogram(colors: &[(u8, u8, u8)]) -> Vec<f32> {
//     let mut histogram = vec![0.0; 64]; // 4x4x4 color bins
    
//     for &(r, g, b) in colors {
//         let r_bin = (r as usize * 4 / 256).min(3);
//         let g_bin = (g as usize * 4 / 256).min(3);
//         let b_bin = (b as usize * 4 / 256).min(3);
//         let index = r_bin * 16 + g_bin * 4 + b_bin;
//         histogram[index] += 1.0;
//     }
    
//     // Normalize
//     let sum: f32 = histogram.iter().sum();
//     if sum > 0.0 {
//         for value in &mut histogram {
//             *value /= sum;
//         }
//     }
    
//     histogram
// }

// fn calculate_brightness(frame: &[u8]) -> f32 {
//     let sum: u32 = frame.chunks(3)
//         .map(|rgb| (rgb[0] as u32 + rgb[1] as u32 + rgb[2] as u32) / 3)
//         .sum();
//     if frame.len() == 0 { 0.0 } else { sum as f32 / (frame.len() / 3) as f32 }
// }

// fn calculate_edge_density(frame: &[u8]) -> f32 {
//     // Simple edge detection approximation
//     if frame.len() < 6 { return 0.0; }
    
//     let mut edge_count = 0;
//     let threshold = 30u8;
    
//     for i in 3..frame.len().saturating_sub(3) {
//         let diff = (frame[i] as i32 - frame[i - 3] as i32).abs();
//         if diff > threshold as i32 {
//             edge_count += 1;
//         }
//     }
    
//     edge_count as f32 / frame.len() as f32
// }

// // Fast similarity comparison function
// pub fn compare_videos(features_a: &VideoFeatures, features_b: &VideoFeatures) -> f32 {
//     // Handle case where one video has no features
//     if features_a.keyframe_hashes.is_empty() || features_b.keyframe_hashes.is_empty() {
//         return 0.0;
//     }
    
//     // Early exit for very different durations
//     let duration_diff = (features_a.duration - features_b.duration).abs();
//     if features_a.duration > 0.0 && features_b.duration > 0.0 && duration_diff > 300.0 { // 5 minute difference
//         return 0.0;
//     }
    
//     // Compare keyframe hashes
//     let keyframe_sim = compare_keyframe_hashes(&features_a.keyframe_hashes, &features_b.keyframe_hashes);
    
//     // Compare color histograms
//     let color_sim = compare_histograms(&features_a.color_histogram, &features_b.color_histogram);
    
//     // Compare scalar features
//     let brightness_diff = (features_a.avg_brightness - features_b.avg_brightness).abs();
//     let brightness_sim = 1.0 - (brightness_diff / 255.0).min(1.0);
    
//     let edge_diff = (features_a.edge_density - features_b.edge_density).abs();
//     let edge_sim = 1.0 - edge_diff.min(1.0);
    
//     // Weighted combination
//     0.6 * keyframe_sim + 0.25 * color_sim + 0.1 * brightness_sim + 0.05 * edge_sim
// }

// fn compare_keyframe_hashes(a: &[u64], b: &[u64]) -> f32 {
//     if a.is_empty() || b.is_empty() {
//         return 0.0;
//     }
    
//     let mut matches = 0;
//     let total_comparisons = a.len().min(b.len());
    
//     for i in 0..total_comparisons {
//         let distance = (a[i] ^ b[i]).count_ones();
//         if distance < 16 { // 75% similarity threshold
//             matches += 1;
//         }
//     }
    
//     matches as f32 / total_comparisons as f32
// }

// fn compare_histograms(a: &[f32], b: &[f32]) -> f32 {
//     if a.len() != b.len() || a.is_empty() {
//         return 0.0;
//     }
    
//     // Cosine similarity for histograms
//     let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
//     let magnitude_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
//     let magnitude_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    
//     if magnitude_a == 0.0 || magnitude_b == 0.0 {
//         0.0
//     } else {
//         (dot_product / (magnitude_a * magnitude_b)).max(0.0).min(1.0)
//     }
// }



use serde::{Deserialize, Serialize};
use std::process::Command;
use anyhow::{Result, Context};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoFeatures {
    pub keyframe_hashes: Vec<u64>,
    pub color_histogram: Vec<f32>,
    pub duration: f32,
    pub resolution: (u32, u32),
    pub avg_brightness: f32,
    pub edge_density: f32,
}

pub fn get_video_features(video_path: &str) -> Result<VideoFeatures> {
    // Default to 16 frames for balanced speed/accuracy
    get_video_features_with_frames(video_path, 16)
}

pub fn get_video_features_with_frames(video_path: &str, num_frames: usize) -> Result<VideoFeatures> {
    let features = extract_all_features(video_path, num_frames)
        .with_context(|| format!("Failed to extract features from {}", video_path))?;
    Ok(features)
}

fn extract_all_features(video_path: &str, num_frames: usize) -> Result<VideoFeatures> {
    // 1. Quick metadata extraction with better error handling
    let (duration, resolution) = extract_metadata(video_path)?;
    
    // 2. Extract evenly spaced frames
    let frames = extract_even_frames(video_path, num_frames, duration)?;
    
    // 3. Extract features from frames
    let mut keyframe_hashes = Vec::with_capacity(frames.len());
    let mut all_colors = Vec::new();
    let mut brightness_sum = 0.0;
    let mut edge_density_sum = 0.0;
    
    for frame in frames {
        // Improved perceptual hash (aHash)
        let hash = compute_ahash(&frame);
        keyframe_hashes.push(hash);
        
        // Quick color analysis
        let colors = quick_color_analysis(&frame);
        all_colors.extend(colors);
        
        // Brightness and edge analysis
        brightness_sum += calculate_brightness(&frame);
        edge_density_sum += calculate_edge_density(&frame);
    }
    
    let color_histogram = create_color_histogram(&all_colors);
    let avg_brightness = if !keyframe_hashes.is_empty() {
        brightness_sum / keyframe_hashes.len() as f32
    } else {
        0.0
    };
    
    let edge_density = if !keyframe_hashes.is_empty() {
        edge_density_sum / keyframe_hashes.len() as f32
    } else {
        0.0
    };
    
    Ok(VideoFeatures {
        keyframe_hashes,
        color_histogram,
        duration,
        resolution,
        avg_brightness,
        edge_density,
    })
}

// Extract evenly spaced frames using FFmpeg
fn extract_even_frames(video_path: &str, num_frames: usize, duration: f32) -> Result<Vec<Vec<u8>>> {
    let fps = if duration > 0.0 {
        num_frames as f32 / duration
    } else {
        // Default for unknown/short duration
        1.0
    };
    
    let output = Command::new("ffmpeg")
        .args([
            "-i", video_path,
            "-vf", &format!("fps={:.3}", fps),
            "-vframes", &num_frames.to_string(),
            "-f", "rawvideo",
            "-pix_fmt", "rgb24",
            "-s", "32x32",  // Larger for better hash accuracy, still fast
            "-v", "quiet",
            "-hide_banner",
            "-"
        ])
        .output()
        .with_context(|| format!("Failed to run ffmpeg on {}", video_path))?;
    
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        eprintln!("FFmpeg warning for {}: {}", video_path, stderr);
    }
    
    let frame_size = 32 * 32 * 3;
    let mut frames = Vec::new();
    
    if output.stdout.is_empty() {
        return Ok(frames);
    }
    
    for chunk in output.stdout.chunks(frame_size) {
        if chunk.len() == frame_size {
            frames.push(chunk.to_vec());
        }
    }
    
    Ok(frames)
}

// Fast metadata extraction with better error handling
fn extract_metadata(video_path: &str) -> Result<(f32, (u32, u32))> {
    let output = Command::new("ffprobe")
        .args([
            "-v", "quiet",
            "-show_entries", "format=duration:stream=width,height",
            "-of", "csv=p=0",
            "-i", video_path
        ])
        .output()
        .with_context(|| format!("Failed to run ffprobe on {}", video_path))?;
    
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        eprintln!("FFprobe warning for {}: {}", video_path, stderr);
        // Return default values instead of failing
        return Ok((0.0, (0, 0)));
    }
    
    let output_str = String::from_utf8(output.stdout)
        .with_context(|| format!("Invalid UTF-8 from ffprobe for {}", video_path))?;
    
    let clean_output = output_str.trim().replace("\n", ",").replace("\r", "");
    let parts: Vec<&str> = clean_output.split(',').collect();
    
    if parts.is_empty() || parts[0].is_empty() {
        return Ok((0.0, (0, 0)));
    }
    
    let duration = parts[0].parse::<f32>().unwrap_or(0.0);
    let width = if parts.len() > 1 { parts[1].parse::<u32>().unwrap_or(0) } else { 0 };
    let height = if parts.len() > 2 { parts[2].parse::<u32>().unwrap_or(0) } else { 0 };
    
    Ok((duration, (width, height)))
}

// Improved average hash (aHash) implementation
fn compute_ahash(frame: &[u8]) -> u64 {
    const WIDTH: usize = 32;
    const HEIGHT: usize = 32;
    const HASH_SIZE: usize = 8;

    let bin_w = WIDTH / HASH_SIZE;
    let bin_h = HEIGHT / HASH_SIZE;

    let mut pixels = [0u8; HASH_SIZE * HASH_SIZE];

    for by in 0..HASH_SIZE {
        for bx in 0..HASH_SIZE {
            let mut sum = 0u32;
            let mut count = 0u32;
            for y in 0..bin_h {
                for x in 0..bin_w {
                    let px = bx * bin_w + x;
                    let py = by * bin_h + y;
                    if px < WIDTH && py < HEIGHT {
                        let idx = (py * WIDTH + px) * 3;
                        let r = frame[idx] as u32;
                        let g = frame[idx + 1] as u32;
                        let b = frame[idx + 2] as u32;
                        sum += (r + g + b) / 3;
                        count += 1;
                    }
                }
            }
            pixels[by * HASH_SIZE + bx] = if count > 0 { (sum / count) as u8 } else { 0 };
        }
    }

    let mean: u32 = pixels.iter().map(|&p| p as u32).sum::<u32>() / (HASH_SIZE * HASH_SIZE) as u32;

    let mut hash: u64 = 0;
    for (i, &p) in pixels.iter().enumerate() {
        if (p as u32) > mean {
            hash |= 1u64 << i;
        }
    }
    hash
}

fn quick_color_analysis(frame: &[u8]) -> Vec<(u8, u8, u8)> {
    let num_pixels = frame.len() / 3;
    let step = num_pixels.max(50);  // Sample at least 50 colors
    let byte_step = step * 3;

    let mut colors = Vec::with_capacity(num_pixels / step);
    for i in (0..frame.len().saturating_sub(2)).step_by(byte_step) {
        colors.push((frame[i], frame[i + 1], frame[i + 2]));
    }
    colors
}

fn create_color_histogram(colors: &[(u8, u8, u8)]) -> Vec<f32> {
    const BINS: usize = 8;  // 8x8x8 for better color resolution
    let total_bins = BINS * BINS * BINS;
    let mut histogram = vec![0.0; total_bins];
    
    for &(r, g, b) in colors {
        let r_bin = (r as usize * BINS / 256).min(BINS - 1);
        let g_bin = (g as usize * BINS / 256).min(BINS - 1);
        let b_bin = (b as usize * BINS / 256).min(BINS - 1);
        let index = r_bin * (BINS * BINS) + g_bin * BINS + b_bin;
        histogram[index] += 1.0;
    }
    
    // Normalize
    let sum: f32 = histogram.iter().sum();
    if sum > 0.0 {
        for value in &mut histogram {
            *value /= sum;
        }
    }
    
    histogram
}

fn calculate_brightness(frame: &[u8]) -> f32 {
    if frame.is_empty() {
        return 0.0;
    }
    let sum: u64 = frame.chunks(3)
        .map(|rgb| ((rgb[0] as u64 + rgb[1] as u64 + rgb[2] as u64) / 3))
        .sum();
    (sum as f32) / (frame.len() as f32 / 3.0)
}

fn calculate_edge_density(frame: &[u8]) -> f32 {
    // Simple edge detection approximation
    if frame.len() < 6 { return 0.0; }
    
    let mut edge_count = 0;
    let threshold = 30u8;
    
    for i in 3..frame.len().saturating_sub(3) {
        let diff = (frame[i] as i32 - frame[i - 3] as i32).abs();
        if diff > threshold as i32 {
            edge_count += 1;
        }
    }
    
    edge_count as f32 / frame.len() as f32
}

// Fast similarity comparison function
pub fn compare_videos(features_a: &VideoFeatures, features_b: &VideoFeatures) -> f32 {
    // Handle case where one video has no features
    if features_a.keyframe_hashes.is_empty() || features_b.keyframe_hashes.is_empty() {
        return 0.0;
    }
    
    // Removed early exit for duration to handle snippets better
    
    // Compare keyframe hashes with improved matching
    let keyframe_sim = compare_keyframe_hashes(&features_a.keyframe_hashes, &features_b.keyframe_hashes);
    
    // Compare color histograms
    let color_sim = compare_histograms(&features_a.color_histogram, &features_b.color_histogram);
    
    // Compare scalar features
    let brightness_diff = (features_a.avg_brightness - features_b.avg_brightness).abs();
    let brightness_sim = 1.0 - (brightness_diff / 255.0).min(1.0);
    
    let edge_diff = (features_a.edge_density - features_b.edge_density).abs();
    let edge_sim = 1.0 - edge_diff.min(1.0);
    
    // Adjusted weights for more emphasis on keyframes
    0.7 * keyframe_sim + 0.2 * color_sim + 0.05 * brightness_sim + 0.05 * edge_sim
}

fn compare_keyframe_hashes(a: &[u64], b: &[u64]) -> f32 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    
    // Use min-distance matching for better snippet detection
    let (shorter, longer) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    
    let mut sim_sum = 0.0;
    for &h in shorter {
        let min_dist = longer.iter().map(|&lh| (h ^ lh).count_ones()).min().unwrap_or(64) as f32;
        sim_sum += 1.0 - min_dist / 64.0;
    }
    
    sim_sum / shorter.len() as f32
}

fn compare_histograms(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    
    // Cosine similarity for histograms
    let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let magnitude_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let magnitude_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    
    if magnitude_a == 0.0 || magnitude_b == 0.0 {
        0.0
    } else {
        (dot_product / (magnitude_a * magnitude_b)).max(0.0).min(1.0)
    }
}