use std::{
    collections::HashSet,
    fs::File,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use gif::{DisposalMethod, Encoder, Repeat};
use image::{Rgb, RgbImage, imageops::overlay};

use crate::frame::Frame;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveFormat {
    Quantize,
    Colors256,
    Colors20,
    Grayscale,
    Monochrome,
}

impl SaveFormat {
    pub const ALL: [SaveFormat; 5] = [
        SaveFormat::Quantize,
        SaveFormat::Colors256,
        SaveFormat::Colors20,
        SaveFormat::Grayscale,
        SaveFormat::Monochrome,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SaveFormat::Quantize => "Quantize",
            SaveFormat::Colors256 => "256 colors",
            SaveFormat::Colors20 => "20 colors",
            SaveFormat::Grayscale => "Grayscale",
            SaveFormat::Monochrome => "Monochrome",
        }
    }

    fn max_colors(self) -> usize {
        match self {
            SaveFormat::Quantize | SaveFormat::Colors256 | SaveFormat::Grayscale => 256,
            SaveFormat::Colors20 => 20,
            SaveFormat::Monochrome => 2,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExportSummary {
    pub path: PathBuf,
    pub bytes: u64,
    pub frames: usize,
    pub optimized_frames: usize,
    pub width: u32,
    pub height: u32,
}

struct IndexedFrame {
    palette: Vec<u8>,
    indices: Vec<u8>,
}

pub fn export_gif(frames: &[Frame], path: &Path, format: SaveFormat) -> Result<ExportSummary> {
    let first = frames.first().context("There are no frames to save.")?;
    let width = first.image.width();
    let height = first.image.height();
    if width == 0 || height == 0 {
        bail!("The captured frames are empty.");
    }
    if width > u16::MAX as u32 || height > u16::MAX as u32 {
        bail!("The recording area is too large for a GIF.");
    }

    let file =
        File::create(path).with_context(|| format!("Could not create {}", path.display()))?;
    let mut encoder = Encoder::new(file, width as u16, height as u16, &[])?;
    encoder.set_repeat(Repeat::Infinite)?;

    let mut previous: Option<RgbImage> = None;
    let mut optimized_frames = 0usize;

    for (index, frame) in frames.iter().enumerate() {
        let image = normalize(&frame.image, width, height);
        let delay = frame.delay_cs.max(2);

        let use_delta = index > 0;
        let mut gif_frame = if use_delta {
            let previous_image = previous.as_ref().expect("checked above");
            let delta = delta_frame(&image, previous_image, format);
            optimized_frames += 1;
            let mut gif_frame = gif::Frame::from_palette_pixels(
                width as u16,
                height as u16,
                delta.indices,
                delta.palette,
                Some(delta.transparent),
            );
            gif_frame.dispose = DisposalMethod::Keep;
            gif_frame
        } else {
            let indexed = quantize(&image, format, format.max_colors());
            let mut gif_frame = gif::Frame::from_palette_pixels(
                width as u16,
                height as u16,
                indexed.indices,
                indexed.palette,
                None,
            );
            gif_frame.dispose = DisposalMethod::Keep;
            gif_frame
        };

        gif_frame.delay = delay;
        encoder.write_frame(&gif_frame)?;
        previous = Some(image);
    }

    drop(encoder);
    let bytes = std::fs::metadata(path)
        .with_context(|| format!("Could not read {}", path.display()))?
        .len();

    Ok(ExportSummary {
        path: path.to_path_buf(),
        bytes,
        frames: frames.len(),
        optimized_frames,
        width,
        height,
    })
}

struct DeltaFrame {
    palette: Vec<u8>,
    indices: Vec<u8>,
    transparent: u8,
}

fn delta_frame(image: &RgbImage, previous: &RgbImage, format: SaveFormat) -> DeltaFrame {
    let quantize_colors = if format.max_colors() >= 256 {
        255
    } else {
        format.max_colors()
    };
    let indexed = quantize(image, format, quantize_colors);

    let mut palette = indexed.palette;
    let transparent = (palette.len() / 3) as u8;
    palette.extend_from_slice(&[0, 255, 0]);

    let mut indices = indexed.indices;
    for (index, (current, old)) in image.pixels().zip(previous.pixels()).enumerate() {
        if current == old {
            indices[index] = transparent;
        }
    }

    DeltaFrame {
        palette,
        indices,
        transparent,
    }
}

fn normalize(image: &RgbImage, width: u32, height: u32) -> RgbImage {
    if image.width() == width && image.height() == height {
        return image.clone();
    }

    let mut canvas = RgbImage::from_pixel(width, height, Rgb([0, 0, 0]));
    overlay(&mut canvas, image, 0, 0);
    canvas
}

fn quantize(image: &RgbImage, format: SaveFormat, max_colors: usize) -> IndexedFrame {
    let max_colors = max_colors.clamp(2, 256);
    match format {
        SaveFormat::Grayscale => grayscale(image, max_colors),
        SaveFormat::Monochrome => monochrome(image),
        SaveFormat::Colors256 if max_colors >= 216 => {
            let palette = fixed_palette(max_colors);
            map_to_palette(image, &palette)
        }
        SaveFormat::Quantize | SaveFormat::Colors256 | SaveFormat::Colors20 => {
            let palette = median_cut_palette(image, max_colors);
            map_to_palette(image, &palette)
        }
    }
}

fn grayscale(image: &RgbImage, colors: usize) -> IndexedFrame {
    let colors = colors.clamp(2, 256);
    let mut palette = Vec::with_capacity(colors * 3);
    for index in 0..colors {
        let value = if colors == 1 {
            0
        } else {
            (index * 255 / (colors - 1)) as u8
        };
        palette.extend_from_slice(&[value, value, value]);
    }

    let mut indices = Vec::with_capacity((image.width() * image.height()) as usize);
    for pixel in image.pixels() {
        let luma = luminance(pixel) as usize;
        let index = if colors == 1 {
            0
        } else {
            (luma * (colors - 1) + 127) / 255
        };
        indices.push(index as u8);
    }

    IndexedFrame { palette, indices }
}

fn monochrome(image: &RgbImage) -> IndexedFrame {
    let palette = vec![0, 0, 0, 255, 255, 255];
    let indices = image
        .pixels()
        .map(|pixel| if luminance(pixel) >= 128 { 1 } else { 0 })
        .collect();
    IndexedFrame { palette, indices }
}

fn fixed_palette(max_colors: usize) -> Vec<u8> {
    let levels = [0u8, 51, 102, 153, 204, 255];
    let mut palette = Vec::with_capacity(max_colors * 3);
    for red in levels {
        for green in levels {
            for blue in levels {
                if palette.len() / 3 >= max_colors {
                    break;
                }
                palette.extend_from_slice(&[red, green, blue]);
            }
        }
    }

    let remaining = max_colors.saturating_sub(palette.len() / 3);
    for index in 0..remaining {
        let value = if remaining <= 1 {
            0
        } else {
            (index * 255 / (remaining - 1)) as u8
        };
        palette.extend_from_slice(&[value, value, value]);
    }
    palette
}

fn median_cut_palette(image: &RgbImage, max_colors: usize) -> Vec<u8> {
    let pixel_count = (image.width() * image.height()) as usize;
    let step = (pixel_count / 50_000).max(1);
    let mut samples: Vec<[u8; 3]> = image.pixels().step_by(step).map(|pixel| pixel.0).collect();

    if samples.is_empty() {
        return vec![0, 0, 0];
    }

    let unique: HashSet<[u8; 3]> = samples.iter().copied().collect();
    if unique.len() <= max_colors {
        let mut palette = Vec::with_capacity(unique.len() * 3);
        for color in unique {
            palette.extend_from_slice(&color);
        }
        return palette;
    }

    let mut buckets: Vec<Vec<[u8; 3]>> = vec![std::mem::take(&mut samples)];
    while buckets.len() < max_colors {
        let Some((bucket_index, _)) = buckets
            .iter()
            .enumerate()
            .filter(|(_, bucket)| bucket.len() > 1)
            .max_by_key(|(_, bucket)| (color_range(bucket), bucket.len()))
        else {
            break;
        };

        let mut bucket = buckets.swap_remove(bucket_index);
        let channel = dominant_channel(&bucket);
        bucket.sort_unstable_by_key(|color| color[channel]);
        let middle = bucket.len() / 2;
        let second = bucket.split_off(middle);
        buckets.push(bucket);
        buckets.push(second);
    }

    let mut palette = Vec::with_capacity(buckets.len() * 3);
    let mut seen = HashSet::new();
    for bucket in buckets {
        if bucket.is_empty() {
            continue;
        }
        let mut sum = [0u64; 3];
        for color in &bucket {
            for channel in 0..3 {
                sum[channel] += color[channel] as u64;
            }
        }
        let len = bucket.len() as u64;
        let color = [
            (sum[0] / len) as u8,
            (sum[1] / len) as u8,
            (sum[2] / len) as u8,
        ];
        if seen.insert(color) {
            palette.extend_from_slice(&color);
        }
    }

    if palette.is_empty() {
        palette.extend_from_slice(&[0, 0, 0]);
    }
    palette
}

fn color_range(bucket: &[[u8; 3]]) -> u8 {
    let mut min = [255u8; 3];
    let mut max = [0u8; 3];
    for color in bucket {
        for channel in 0..3 {
            min[channel] = min[channel].min(color[channel]);
            max[channel] = max[channel].max(color[channel]);
        }
    }
    (0..3)
        .map(|channel| max[channel].saturating_sub(min[channel]))
        .max()
        .unwrap_or(0)
}

fn dominant_channel(bucket: &[[u8; 3]]) -> usize {
    let mut min = [255u8; 3];
    let mut max = [0u8; 3];
    for color in bucket {
        for channel in 0..3 {
            min[channel] = min[channel].min(color[channel]);
            max[channel] = max[channel].max(color[channel]);
        }
    }
    (0..3)
        .max_by_key(|&channel| max[channel].saturating_sub(min[channel]))
        .unwrap_or(0)
}

fn map_to_palette(image: &RgbImage, palette: &[u8]) -> IndexedFrame {
    let color_count = (palette.len() / 3).clamp(1, 256);
    let mut lookup = vec![0u8; 32 * 32 * 32];

    for red in 0..32usize {
        for green in 0..32usize {
            for blue in 0..32usize {
                let target = [
                    (red * 8 + 4) as i32,
                    (green * 8 + 4) as i32,
                    (blue * 8 + 4) as i32,
                ];
                let mut best = 0usize;
                let mut best_distance = i32::MAX;
                for index in 0..color_count {
                    let color = &palette[index * 3..index * 3 + 3];
                    let distance = (target[0] - color[0] as i32).pow(2)
                        + (target[1] - color[1] as i32).pow(2)
                        + (target[2] - color[2] as i32).pow(2);
                    if distance < best_distance {
                        best_distance = distance;
                        best = index;
                    }
                }
                lookup[(red << 10) | (green << 5) | blue] = best as u8;
            }
        }
    }

    let indices = image
        .pixels()
        .map(|pixel| {
            let [red, green, blue] = pixel.0;
            lookup[(((red as usize) >> 3) << 10)
                | (((green as usize) >> 3) << 5)
                | ((blue as usize) >> 3)]
        })
        .collect();

    IndexedFrame {
        palette: palette.to_vec(),
        indices,
    }
}

fn luminance(pixel: &Rgb<u8>) -> u8 {
    ((pixel[0] as u32 * 299 + pixel[1] as u32 * 587 + pixel[2] as u32 * 114) / 1000) as u8
}

#[cfg(test)]
mod tests {
    use std::{fs::File, path::PathBuf, time::SystemTime};

    use image::{Rgb, RgbImage};

    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("gifcam-{name}-{stamp}.gif"))
    }

    fn test_frames() -> Vec<Frame> {
        let mut frames = Vec::new();
        for index in 0..5u8 {
            let mut image = RgbImage::from_pixel(32, 24, Rgb([10, 20, 30]));
            for y in 0..24 {
                for x in 0..32 {
                    image.put_pixel(
                        x,
                        y,
                        Rgb([
                            (x * 7 + index as u32 * 11) as u8,
                            (y * 9 + index as u32 * 5) as u8,
                            (x * y + index as u32 * 13) as u8,
                        ]),
                    );
                }
            }
            frames.push(Frame::new(index as u64, image, 8));
        }
        frames
    }

    #[test]
    fn exports_every_format_as_a_valid_animated_gif() {
        let frames = test_frames();
        for format in SaveFormat::ALL {
            let path = temp_path(format.label().replace(' ', "-").as_str());
            let summary = export_gif(&frames, &path, format).unwrap();
            assert_eq!(summary.frames, frames.len());
            assert_eq!(summary.width, 32);
            assert_eq!(summary.height, 24);
            assert!(summary.optimized_frames > 0);
            assert!(summary.bytes > 0);

            let options = gif::DecodeOptions::new();
            let mut decoder = options.read_info(File::open(&path).unwrap()).unwrap();
            let mut count = 0;
            while let Some(frame) = decoder.read_next_frame().unwrap() {
                assert_eq!(frame.width, 32);
                assert_eq!(frame.height, 24);
                count += 1;
            }
            assert_eq!(count, frames.len(), "{format:?}");
            let _ = std::fs::remove_file(path);
        }
    }
}
