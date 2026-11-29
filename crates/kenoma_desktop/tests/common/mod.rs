//! Helpers shared by the tests that need a GPU.

use std::io::Write as _;
use std::path::Path;

use kenoma_desktop::gpu::{Gpu, GpuError};

/// Opens a GPU device with no window. When the machine has no usable adapter
/// the calling test cannot run: this says so on the terminal and returns
/// `None`, and the test returns without asserting anything.
pub fn gpu_or_skip(test: &str) -> Option<Gpu> {
    match Gpu::headless() {
        Ok(gpu) => Some(gpu),
        Err(GpuError::NoAdapter(reason)) => {
            // Written to the process's stderr directly, which the test
            // harness does not capture, so the line is seen even when the
            // test "passes".
            let _ = writeln!(
                std::io::stderr(),
                "\nSKIPPED {test}: no GPU adapter is available, so nothing was rendered ({reason})\n"
            );
            None
        }
        Err(other) => panic!("a GPU adapter exists but could not be used: {other}"),
    }
}

/// Prints a line that is shown even when the harness captures test output.
#[allow(
    dead_code,
    reason = "not every test file that includes this module reports timings"
)]
pub fn report(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// The RGBA value of pixel (`x`, `y`) in a tightly packed image `width` pixels wide.
#[allow(
    dead_code,
    reason = "not every test file that includes this module samples pixels"
)]
pub fn pixel(pixels: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let start = (y as usize * width as usize + x as usize) * 4;
    match pixels.get(start..start + 4) {
        Some(&[r, g, b, a]) => [r, g, b, a],
        _ => panic!("pixel ({x}, {y}) is outside the image"),
    }
}

/// How many different colours an RGBA image contains.
#[allow(
    dead_code,
    reason = "not every test file that includes this module counts colours"
)]
pub fn distinct_colours(pixels: &[u8]) -> usize {
    pixels
        .chunks_exact(4)
        .collect::<std::collections::HashSet<_>>()
        .len()
}

/// Decodes an 8-bit RGBA PNG into its width, height and pixels.
#[allow(
    dead_code,
    reason = "not every test file that includes this module reads PNG files"
)]
pub fn read_png(path: &Path) -> (u32, u32, Vec<u8>) {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) => panic!("{} could not be opened: {error}", path.display()),
    };
    let mut reader = match png::Decoder::new(std::io::BufReader::new(file)).read_info() {
        Ok(reader) => reader,
        Err(error) => panic!("{} is not a readable PNG: {error}", path.display()),
    };
    let Some(size) = reader.output_buffer_size() else {
        panic!("{} is too large to decode", path.display());
    };
    let mut pixels = vec![0; size];
    let info = match reader.next_frame(&mut pixels) {
        Ok(info) => info,
        Err(error) => panic!("{} could not be decoded: {error}", path.display()),
    };
    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    pixels.truncate(info.buffer_size());
    (info.width, info.height, pixels)
}
