use crate::deliver;

pub fn record_decision(
    log: &deliver::DeliveryLog,
    capture: &deliver::Capture,
    reason: deliver::Reason,
    diff: Option<&deliver::PixelDiff>,
    drift: &deliver::DriftTolerance,
) {
    let media = match capture.artifact.media {
        deliver::Media::Png => "png",
        deliver::Media::Mp4 => "mp4",
    };
    let mut fields = vec![
        ("label", capture.artifact.label.clone()),
        ("status", capture.status_word().to_string()),
        ("reason", reason.word().to_string()),
        ("media", media.to_string()),
    ];
    if let Some(seen) = diff {
        fields.push(("changed_px", seen.changed_pixels.to_string()));
        fields.push(("regions", seen.regions.len().to_string()));
        fields.push(("boxes", deliver::DeliveryLog::boxes_word(seen)));
        if let Some(largest) = seen.regions.iter().max_by_key(|region| region.pixels) {
            fields.push(("largest_px", largest.pixels.to_string()));
            let area = largest.width.saturating_mul(largest.height);
            let density = f64::from(largest.pixels) / f64::from(area.max(1));
            fields.push(("largest_density", format!("{density:.2}")));
        }
        if let Some(relative) = log.write_diff_png(capture, seen, drift) {
            fields.push(("diff_png", relative));
        }
    }
    log.append_line("decision", &fields);
}

#[cfg(test)]
mod tests {
    use super::record_decision;
    use crate::deliver;
    use crate::testing::capture;

    const BACKGROUND: image::Rgba<u8> = image::Rgba([10, 12, 16, 255]);
    const LINE: image::Rgba<u8> = image::Rgba([250, 250, 250, 255]);
    const RED: image::Rgba<u8> = image::Rgba([200, 40, 40, 255]);
    const BLUE: image::Rgba<u8> = image::Rgba([40, 40, 200, 255]);

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let log = deliver::DeliveryLog::from_out_dir_and_scene(dir.path(), "ui");
        let seen = capture(
            "out/ui__one.png",
            "one room",
            deliver::Media::Png,
            deliver::Status::Same,
        );
        let tolerance = deliver::DriftTolerance::default();
        record_decision(
            &log,
            &seen,
            deliver::Reason::DriftWithinTolerance,
            None,
            &tolerance,
        );
        let text = std::fs::read_to_string(&log.path).unwrap();
        assert!(text.contains("event=decision"));
        assert!(text.contains("label=one room"));
        assert!(text.contains("status=same"));
        assert!(text.contains("reason=drift_within_tolerance"));
        assert!(text.contains("media=png"));
        assert!(!text.contains("changed_px="));
        assert!(!text.contains("diff_png="));
        assert!(!text.contains("largest_px="));
        assert!(!text.contains("largest_density="));
        let box_diff = deliver::PixelDiff {
            changed_pixels: 118,
            regions: vec![deliver::ChangedRegion {
                x: 120,
                y: 40,
                width: 18,
                height: 6,
                pixels: 100,
                is_drift: true,
            }],
        };
        assert_eq!(
            deliver::DeliveryLog::boxes_word(&box_diff),
            "[(120,40 18x6 drift)]"
        );

        let mut baseline = image::RgbaImage::from_pixel(24, 24, BACKGROUND);
        for x in 0..24 {
            baseline.put_pixel(x, 2, LINE);
        }
        for y in 10..20 {
            for x in 4..14 {
                baseline.put_pixel(x, y, RED);
            }
        }
        baseline.save(dir.path().join("ui__one_room.png")).unwrap();
        let mut current = image::RgbaImage::from_pixel(24, 24, BACKGROUND);
        for x in 0..24 {
            current.put_pixel(x, 3, LINE);
        }
        for y in 10..20 {
            for x in 4..14 {
                current.put_pixel(x, y, BLUE);
            }
        }
        let staged = dir.path().join("staged.png");
        current.save(&staged).unwrap();
        let changed = capture(
            staged,
            "one room",
            deliver::Media::Png,
            deliver::Status::Changed,
        );
        let diff = tolerance.pixel_diff(&baseline, &current);
        assert_eq!(diff.regions.len(), 2);
        record_decision(
            &log,
            &changed,
            deliver::Reason::ClustersExceedDrift,
            Some(&diff),
            &tolerance,
        );
        let text = std::fs::read_to_string(&log.path).unwrap();
        assert!(text.contains("changed_px=148"));
        assert!(text.contains("regions=2"));
        assert!(text.contains("largest_px=100"));
        assert!(text.contains("largest_density=1.00"));
        let file_name = format!("{}_ui_one_room_diff.png", log.run_id);
        assert!(text.contains(&format!("diff_png=_log/{file_name}")));
        let png = dir.path().join("_log").join(file_name);
        assert!(png.exists());
        let rendered = image::open(&png).unwrap().to_rgba8();
        assert_eq!(*rendered.get_pixel(0, 0), image::Rgba([54, 54, 54, 255]));
        assert_eq!(*rendered.get_pixel(8, 14), image::Rgba([255, 32, 160, 255]));
        assert_eq!(*rendered.get_pixel(5, 2), image::Rgba([0, 200, 255, 255]));
        assert_eq!(*rendered.get_pixel(3, 10), image::Rgba([255, 240, 0, 255]));
    }
}
