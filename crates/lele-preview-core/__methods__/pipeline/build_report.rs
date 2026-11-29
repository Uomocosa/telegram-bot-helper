use std::time::Duration;

use crate::Error;
use crate::deliver;
use crate::pipeline;
use crate::preview;
use crate::report::Report;
use crate::timeline;
use crate::traits::Capturer;

pub fn build_report(
    spec: &pipeline::SceneSpec,
    config: &preview::Config,
    capturer: &mut impl Capturer,
) -> Result<Report, Error> {
    spec.check()?;
    let staging_root = deliver::Artifact::staging_root(&config.out_dir, &spec.name);
    let _ = std::fs::remove_dir_all(&staging_root);
    std::fs::create_dir_all(&staging_root).map_err(Error::Io)?;
    let mut rendered = Vec::new();
    for label in &spec.states {
        let out = staging_root.join(format!(
            "{}__{}.png",
            spec.name,
            deliver::Artifact::slug(label)
        ));
        let _image = capturer.capture_state(label, &out)?;
        rendered.push(preview::RenderedState {
            path: out.clone(),
            label: label.clone(),
            pixel_hash: deliver::Artifact::hash_png_pixels(&out)?,
        });
    }
    let shot_captures = deliver::Capture::collect(
        &spec.name,
        spec.kind,
        &rendered,
        &config.out_dir,
        &config.drift,
    )?;
    let clip = match spec.timeline.as_ref() {
        None => None,
        Some(clip) => {
            let staging_frames = deliver::Artifact::staging_frames_dir(&staging_root, &spec.name);
            let _ = std::fs::remove_dir_all(&staging_frames);
            std::fs::create_dir_all(&staging_frames).map_err(Error::Io)?;
            let total = config.lead_in_frames.saturating_add(clip.frames);
            let step = Duration::from_secs_f64(1.0 / f64::from(clip.fps));
            let mut frames = Vec::new();
            let mut hashes = Vec::new();
            for index in 0..total {
                capturer.advance(step);
                let path = staging_frames.join(format!("frame-{:04}.png", index.saturating_add(1)));
                let _image = capturer.capture_frame(&path)?;
                hashes.push(deliver::Artifact::hash_png_pixels(&path)?);
                frames.push(path);
            }
            if hashes.windows(2).all(|pair| pair.first() == pair.get(1)) {
                return Err(Error::StaticClip {
                    scene: spec.name.clone(),
                    label: clip.label.clone(),
                });
            }
            let out = staging_root.join(format!(
                "{}__{}.mp4",
                spec.name,
                deliver::Artifact::slug(&clip.label)
            ));
            timeline::ClipSpec::ffmpeg_encode(&frames, clip.fps, &out, &staging_frames)?;
            let artifact = deliver::Artifact {
                scene: spec.name.clone(),
                label: clip.label.clone(),
                fingerprint: deliver::Artifact::fingerprint_of(
                    &spec.name,
                    &format!("clip:{}", clip.label),
                ),
                pixel_hash: deliver::Artifact::clip_hash(clip.fps, &hashes),
                media: deliver::Media::Mp4,
                kind: spec.kind,
            };
            let status = artifact.clip_status_against_baseline(&config.out_dir, clip.fps)?;
            Some(deliver::Capture {
                path: out,
                artifact,
                status,
            })
        }
    };
    Ok(Report {
        captures: shot_captures,
        clip,
    })
}

#[cfg(test)]
mod tests {
    use super::build_report;
    use crate::pipeline;
    use crate::preview;
    use crate::scene;
    use crate::testing::fakes::no_capturer::NoCapturer;

    #[test]
    fn test_usage() {
        let spec = pipeline::SceneSpec {
            name: String::from("ui"),
            kind: scene::Kind::System,
            states: Vec::new(),
            timeline: None,
        };
        let mut capturer = NoCapturer;
        assert!(
            build_report(&spec, &preview::Config::default(), &mut capturer).is_err(),
            "a scene with no states is rejected before any capture is attempted"
        );
    }
}
