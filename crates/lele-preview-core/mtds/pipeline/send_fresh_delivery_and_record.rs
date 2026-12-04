use crate::Error;
use crate::deliver;
use crate::pipeline;
use crate::preview;

const ALBUM_LIMIT: usize = 10;

pub fn send_fresh_delivery_and_record(
    spec: &pipeline::SceneSpec,
    fresh: &mut deliver::FreshDelivery,
    config: &preview::Config,
    staging_root: &std::path::Path,
    log: &deliver::DeliveryLog,
) -> Result<usize, Error> {
    let mut order = Vec::with_capacity(
        fresh
            .captures
            .len()
            .saturating_add(usize::from(fresh.clip.is_some())),
    );
    for index in 0..fresh.captures.len() {
        order.push((index, false));
    }
    if fresh.clip.is_some() {
        order.push((0, true));
    }
    let caption = {
        let mut all_refs: Vec<&deliver::Capture> = fresh.captures.iter().collect();
        if let Some(clip) = fresh.clip.as_ref() {
            all_refs.push(clip);
        }
        deliver::Capture::caption(spec.kind, &spec.name, &all_refs)
    };
    let mut total: usize = 0;
    let resend_all = deliver::Capture::is_resend_all_requested();
    let chunks: Vec<&[(usize, bool)]> = order.chunks(ALBUM_LIMIT).collect();
    for (chunk_index, chunk) in chunks.iter().enumerate() {
        if !resend_all && !fresh.chunk_is_sendable(chunk) {
            pipeline::Pipeline::drop_positions_staged(spec, fresh, chunk, config, staging_root);
            continue;
        }
        let refs = fresh.chunk_refs(chunk);
        let send_result = (config.send_preview_group)(&refs, &caption);
        log.record_send(chunk_index, &refs, resend_all, &send_result);
        if let Ok(sent) = &send_result
            && *sent > 0
        {
            for capture in &refs {
                if !capture.is_sendable() {
                    let why = if resend_all {
                        "resend_all"
                    } else {
                        "album_with_changed_sibling"
                    };
                    log.record_sent_unchanged(capture, why);
                }
            }
        }
        drop(refs);
        match send_result {
            Ok(0) => {
                pipeline::Pipeline::stash_positions_to_unsent(
                    spec,
                    fresh,
                    chunk,
                    config,
                    staging_root,
                );
            }
            Ok(sent) => {
                total = total.saturating_add(sent);
                pipeline::Pipeline::settle_positions_sent(
                    spec,
                    fresh,
                    chunk,
                    config,
                    staging_root,
                    resend_all,
                );
            }
            Err(error) => {
                pipeline::Pipeline::stash_positions_to_unsent(
                    spec,
                    fresh,
                    chunk,
                    config,
                    staging_root,
                );
                for rest in chunks.iter().skip(chunk_index.saturating_add(1)) {
                    pipeline::Pipeline::stash_positions_to_unsent(
                        spec,
                        fresh,
                        rest,
                        config,
                        staging_root,
                    );
                }
                return Err(error);
            }
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use crate::deliver;
    use crate::pipeline;
    use crate::scene;
    use crate::testing::config_with;
    use crate::testing::recording_send;
    use crate::testing::staging_capture;

    use super::send_fresh_delivery_and_record;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let staging_root = deliver::Artifact::staging_root(dir.path(), "ui");
        let config = config_with(dir.path(), recording_send);
        let spec = pipeline::SceneSpec {
            name: String::from("ui"),
            kind: scene::Kind::System,
            states: Vec::new(),
            timeline: None,
        };
        let mut fresh = deliver::FreshDelivery {
            captures: vec![staging_capture(
                dir.path(),
                "ui",
                "one",
                9,
                9,
                9,
                deliver::Status::Changed,
            )],
            reasons: vec![deliver::Reason::NoBaseline],
            diffs: vec![None],
            clip: None,
            clip_reason: None,
        };
        let log = deliver::DeliveryLog::from_out_dir_and_scene(dir.path(), "ui");
        let sent = send_fresh_delivery_and_record(&spec, &mut fresh, &config, &staging_root, &log)
            .unwrap();
        assert_eq!(sent, 1);
    }
}
