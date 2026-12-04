use std::time::Duration;

use crate::PreviewApp;

const TIMELINE_SETTLE_UPDATES: u32 = 5;

pub fn capturer_advance(app: &mut PreviewApp, step: Duration) {
    if !app.is_warmed {
        app.warmup();
        app.is_warmed = true;
    }
    if app.advance_count == app.lead_in_frames
        && let Some(apply) = app.timeline_apply
    {
        apply(app.app.world_mut());
    }
    PreviewApp::advance(app, step);
    for _ in 0..TIMELINE_SETTLE_UPDATES {
        app.app.update();
    }
    app.advance_count = app.advance_count.saturating_add(1);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::capturer_advance;
    use crate::PreviewApp;
    use crate::preview;

    #[test]
    fn test_usage() {
        let mut app = PreviewApp {
            app: bevy::prelude::App::new(),
            target: bevy::prelude::Handle::default(),
            config: preview::Config::default(),
            build: |_| {},
            state_applies: Vec::new(),
            timeline_apply: None,
            lead_in_frames: 0,
            advance_count: 0,
            is_warmed: true,
        };
        capturer_advance(&mut app, Duration::ZERO);
        assert_eq!(app.advance_count, 1);
    }
}
