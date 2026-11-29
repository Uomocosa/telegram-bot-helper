use std::path::Path;

use image::Pixel;

use crate::basic;
use crate::deliver;

const REAL_CHANGE: image::Rgba<u8> = image::Rgba([255, 32, 160, 255]);
const DRIFT_CHANGE: image::Rgba<u8> = image::Rgba([0, 200, 255, 255]);
const REGION_OUTLINE: image::Rgba<u8> = image::Rgba([255, 240, 0, 255]);

pub fn write_diff_png(
    log: &deliver::DeliveryLog,
    capture: &deliver::Capture,
    diff: &deliver::PixelDiff,
    drift: &deliver::DriftTolerance,
) -> Option<String> {
    let log_dir = log.path.parent()?;
    let out_dir = log_dir.parent()?;
    let baseline_path = capture.artifact.delivered_path(out_dir);
    let baseline = match image::open(&baseline_path) {
        Ok(image) => image.to_rgba8(),
        Err(error) => {
            tracing::warn!("diff png baseline unavailable: {error}");
            return None;
        }
    };
    let current = match image::open(&capture.path) {
        Ok(image) => image.to_rgba8(),
        Err(error) => {
            tracing::warn!("diff png new image unavailable: {error}");
            return None;
        }
    };
    if baseline.dimensions() != current.dimensions() {
        return None;
    }
    let (width, height) = current.dimensions();
    if width == 0 || height == 0 {
        return None;
    }
    let mask = drift.changed_mask(&baseline, &current);
    let clusters = drift.changed_clusters(&mask, width, height);
    let mut rendered = image::RgbaImage::from_fn(width, height, |x, y| {
        let pixel = current.get_pixel(x, y);
        let grey = pixel
            .channels()
            .iter()
            .take(3)
            .copied()
            .map(u32::from)
            .sum::<u32>()
            .saturating_div(3);
        let dimmed = u8::try_from(grey.saturating_div(2).saturating_add(48)).unwrap_or(u8::MAX);
        image::Rgba([dimmed, dimmed, dimmed, 255])
    });
    let last_x = width.saturating_sub(1);
    let last_y = height.saturating_sub(1);
    for region in &diff.regions {
        let left = region.x.saturating_sub(1).min(last_x);
        let top = region.y.saturating_sub(1).min(last_y);
        let right = region.x.saturating_add(region.width).min(last_x);
        let bottom = region.y.saturating_add(region.height).min(last_y);
        for x in left..=right {
            rendered.put_pixel(x, top, REGION_OUTLINE);
            rendered.put_pixel(x, bottom, REGION_OUTLINE);
        }
        for y in top..=bottom {
            rendered.put_pixel(left, y, REGION_OUTLINE);
            rendered.put_pixel(right, y, REGION_OUTLINE);
        }
    }
    for cluster in clusters {
        let colour = if drift.is_cluster_drift(&cluster, &baseline, &current) {
            DRIFT_CHANGE
        } else {
            REAL_CHANGE
        };
        for (x, y) in cluster {
            rendered.put_pixel(x, y, colour);
        }
    }
    let file_name = format!(
        "{}_{}_{}_diff.png",
        log.run_id,
        deliver::Artifact::slug(&log.scene),
        deliver::Artifact::slug(&capture.artifact.label)
    );
    if let Err(error) = std::fs::create_dir_all(log_dir) {
        tracing::warn!("diff png directory unavailable: {error}");
        return None;
    }
    if let Err(error) = rendered.save(log_dir.join(&file_name)) {
        tracing::warn!("diff png save failed: {error}");
        return None;
    }
    Some(
        Path::new(basic::constants::LOG_DIR)
            .join(file_name)
            .to_string_lossy()
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::write_diff_png;
    use crate::deliver;
    use crate::testing::capture;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let baseline = image::RgbaImage::from_pixel(6, 6, image::Rgba([10, 12, 16, 255]));
        baseline.save(dir.path().join("ui__one.png")).unwrap();
        let mut current = baseline.clone();
        for x in 1..5 {
            current.put_pixel(x, 3, image::Rgba([200, 40, 40, 255]));
        }
        let staged = dir.path().join("staged.png");
        current.save(&staged).unwrap();
        let item = capture(
            &staged,
            "one",
            deliver::Media::Png,
            deliver::Status::Changed,
        );
        let log = deliver::DeliveryLog::from_out_dir_and_scene(dir.path(), "ui");
        let diff = deliver::DriftTolerance::default().pixel_diff(&baseline, &current);
        let relative = write_diff_png(&log, &item, &diff, &deliver::DriftTolerance::default())
            .expect("renders a diff png");
        assert!(relative.starts_with("_log/"));
        let png = dir.path().join(&relative);
        assert!(png.exists());
        let rendered = image::open(&png).unwrap().to_rgba8();
        assert_eq!(rendered.dimensions(), (6, 6));
    }
}
